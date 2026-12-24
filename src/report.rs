use anyhow::{bail, ensure, Context, Result};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub fn median(values: &[f64]) -> Result<f64> {
    ensure!(
        !values.is_empty() && values.iter().all(|v| v.is_finite()),
        "invalid measurements"
    );
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let half = sorted.len() / 2;
    Ok((sorted[(sorted.len() - 1) / 2] + sorted[half]) / 2.)
}

fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    let idx = p * (sorted.len() - 1) as f64;
    let lo = idx.floor() as usize;
    let hi = idx.ceil() as usize;
    let frac = idx - lo as f64;
    sorted[lo] + frac * (sorted[hi] - sorted[lo])
}

fn format_duration(seconds: f64) -> String {
    if seconds >= 1e-3 {
        format!("{:.3} ms", seconds * 1e3)
    } else {
        format!("{:.3} us", seconds * 1e6)
    }
}

fn comparison(pairs: &[[f64; 2]]) -> Result<String> {
    ensure!(
        !pairs.is_empty() && pairs.iter().flatten().all(|x| *x > 0. && x.is_finite()),
        "invalid timing"
    );
    let mut changes: Vec<_> = pairs.iter().map(|[a, b]| 100. * (1. - b / a)).collect();
    changes.sort_by(f64::total_cmp);
    let iqr = percentile_sorted(&changes, 0.75) - percentile_sorted(&changes, 0.25);
    let wins = changes.iter().filter(|x| **x > 0.).count();
    Ok(format!(
        "{:+.2}% time saved (IQR {iqr:.2} pp), {wins}/{} wins",
        median(&changes)?,
        changes.len()
    ))
}

fn paired_report(data: BTreeMap<String, Vec<[f64; 2]>>) -> Result<String> {
    ensure!(!data.is_empty(), "no paired cases");
    let mut lines = String::new();
    for (name, pairs) in data {
        lines.push_str(&format!("{name} {}\n", comparison(&pairs)?));
    }
    Ok(lines)
}

fn cpython_report(data: BTreeMap<String, BTreeMap<String, Vec<f64>>>) -> Result<String> {
    ensure!(!data.is_empty(), "no cases");
    let mut lines = String::new();
    for (name, series) in data {
        let base = series.get("main").context("missing main")?;
        ensure!(
            series.values().all(|samples| samples.len() == base.len()
                && samples.iter().all(|v| *v > 0. && v.is_finite())),
            "invalid or unbalanced series {name}"
        );
        lines.push_str(&name);
        let contrasts: &[(&str, &str)] = if series.contains_key("pgo") {
            &[
                ("main", "pgo"),
                ("main", "lto"),
                ("main", "pgo+lto"),
                ("pgo", "pgo+lto"),
                ("lto", "pgo+lto"),
            ]
        } else if series.contains_key("split-scalar") {
            &[
                ("main", "swar"),
                ("main", "split-scalar"),
                ("swar", "split-scalar"),
            ]
        } else {
            &[("main", "candidate")]
        };
        for &(from, to) in contrasts {
            let from_samples = series
                .get(from)
                .with_context(|| format!("missing {from}"))?;
            let to_samples = series.get(to).with_context(|| format!("missing {to}"))?;
            let pairs: Vec<_> = from_samples
                .iter()
                .zip(to_samples)
                .map(|(&a, &b)| [a, b])
                .collect();
            if contrasts.len() > 1 {
                lines.push_str(&format!(" [{from} -> {to}: {}]", comparison(&pairs)?));
            } else {
                lines.push_str(&format!(" {}", comparison(&pairs)?));
            }
        }
        for (engine, values) in series {
            lines.push_str(&format!(" {engine}={}", format_duration(median(&values)?)));
        }
        lines.push('\n');
    }
    Ok(lines)
}

type NdjsonSample = (f64, u64, u64);

fn ndjson_report(bytes: &[u8]) -> Result<String> {
    let mut reader = csv::Reader::from_reader(bytes);
    ensure!(
        reader.headers()?.iter().eq([
            "round",
            "engine",
            "rows",
            "seconds",
            "ns_per_row",
            "fallbacks"
        ]),
        "unknown CSV columns"
    );
    let mut series = BTreeMap::<String, BTreeMap<usize, NdjsonSample>>::new();
    for row in reader.records() {
        let row = row?;
        let round: usize = row[0].parse()?;
        let count: u64 = row[2].parse()?;
        let seconds: f64 = row[3].parse()?;
        let ns: f64 = row[4].parse()?;
        let fallbacks: u64 = row[5].parse()?;
        ensure!(
            count > 0
                && seconds > 0.
                && ns > 0.
                && fallbacks <= count
                && (seconds * 1e9 / count as f64 / ns - 1.).abs() < 0.0001,
            "invalid row {row:?}"
        );
        ensure!(
            series
                .entry(row[1].into())
                .or_default()
                .insert(round, (ns, count, fallbacks))
                .is_none(),
            "duplicate round {round}"
        );
    }
    ensure!(series.len() >= 2, "expected at least two engines");
    let expected_rounds = series
        .values()
        .next()
        .map(BTreeMap::len)
        .filter(|&n| n > 0)
        .context("empty series")?;
    for (name, rounds) in &series {
        ensure!(
            rounds.keys().copied().eq(0..expected_rounds),
            "incomplete series {name}"
        );
    }

    let mut ordered = Vec::new();
    for preferred in ["yyjson", "yyjson_pool", "simdjson_dom", "yyjson_scratch"] {
        if series.contains_key(preferred) {
            ordered.push(preferred.to_string());
        }
    }
    for name in series.keys() {
        if !ordered.iter().any(|existing| existing == name) {
            ordered.push(name.clone());
        }
    }

    let scratch = series.get("yyjson_scratch");
    let mut output = String::new();
    for name in ordered {
        let times = &series[&name];
        let ns_values: Vec<_> = times.values().map(|&(ns, _, _)| ns).collect();
        let total_rows: u64 = times.values().map(|&(_, rows, _)| rows).sum();
        let total_fallbacks: u64 = times.values().map(|&(_, _, fb)| fb).sum();
        output.push_str(&format!("{name} {:.2} ns/row", median(&ns_values)?));
        if total_fallbacks > 0 {
            let pct = 100. * total_fallbacks as f64 / total_rows as f64;
            output.push_str(&format!(
                " (fallbacks {total_fallbacks}/{total_rows}, {pct:.2}%)"
            ));
        }
        if let Some(scratch_times) = scratch.filter(|_| name != "yyjson_scratch") {
            let pairs: Vec<_> = times
                .iter()
                .map(|(i, &(t, _, _))| {
                    let s = scratch_times.get(i).context("missing pair")?.0;
                    Ok([t, s])
                })
                .collect::<Result<_>>()?;
            output.push_str(&format!(" vs scratch {}", comparison(&pairs)?));
        }
        output.push('\n');
    }
    Ok(output)
}

fn summarize(path: &str) -> Result<String> {
    let bytes = fs::read(path)?;
    let is_csv = matches!(
        Path::new(path).extension().and_then(|e| e.to_str()),
        Some(ext) if ext.eq_ignore_ascii_case("csv")
    );
    if is_csv {
        return ndjson_report(&bytes);
    }
    let mut data: serde_json::Value = serde_json::from_slice(&bytes)?;
    if let Some(seconds) = data.get_mut("seconds") {
        return cpython_report(serde_json::from_value(seconds.take())?);
    }
    if data.is_object() {
        return paired_report(serde_json::from_value(data)?);
    }
    bail!("expected a report")
}

pub fn files(paths: &[&str]) -> Result<()> {
    let reports: Vec<_> = paths
        .par_iter()
        .map(|path| summarize(path).with_context(|| path.to_string()))
        .collect::<Result<_>>()?;
    for (path, report) in paths.iter().zip(reports) {
        println!("{path}\n{report}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_samples() {
        assert!(comparison(&[]).is_err());
        assert!(comparison(&[[0., 1.]]).is_err());
        assert!(comparison(&[[1., f64::NAN]]).is_err());
        assert!(median(&[]).is_err());
        assert!(median(&[1., f64::INFINITY]).is_err());
        assert!(ndjson_report(include_bytes!("../results/ndjson-telemetry.csv")).is_ok());
        assert!(ndjson_report(
            b"round,engine,rows,seconds,ns_per_row,fallbacks\n0,yyjson,1,1,1000000000,0\n"
        )
        .is_err());
    }

    #[test]
    fn rejects_duplicate_and_bad_fallback_rows() {
        let dup = b"round,engine,rows,seconds,ns_per_row,fallbacks\n\
0,yyjson,10,0.001,100000,0\n\
0,yyjson,10,0.001,100000,0\n\
0,yyjson_scratch,10,0.001,100000,0\n";
        assert!(ndjson_report(dup).is_err());
        let bad_fb = b"round,engine,rows,seconds,ns_per_row,fallbacks\n\
0,yyjson,10,0.001,100000,11\n\
0,yyjson_scratch,10,0.001,100000,0\n";
        assert!(ndjson_report(bad_fb).is_err());
    }

    #[test]
    fn supports_custom_round_count_and_reports_fallbacks() {
        let csv = b"round,engine,rows,seconds,ns_per_row,fallbacks\n\
0,yyjson,100,0.01,100000,0\n\
0,yyjson_scratch,100,0.008,80000,5\n\
1,yyjson,100,0.01,100000,0\n\
1,yyjson_scratch,100,0.008,80000,5\n";
        let report = ndjson_report(csv).unwrap();
        assert!(report.contains("fallbacks 10/200, 5.00%"));
        assert!(report.contains("+20.00% time saved"));
    }

    #[test]
    fn pairs_before_reducing() {
        assert_eq!(
            comparison(&[[2., 1.], [100., 110.]]).unwrap(),
            "+20.00% time saved (IQR 30.00 pp), 1/2 wins"
        );
    }

    #[test]
    fn formats_units_and_validates_cpython_report() {
        assert_eq!(format_duration(0.000_050), "50.000 us");
        assert_eq!(format_duration(0.019_5), "19.500 ms");
        assert!(cpython_report(BTreeMap::new()).is_err());
        let mut unbalanced = BTreeMap::new();
        let mut inner = BTreeMap::new();
        inner.insert("main".to_string(), vec![1., 2.]);
        inner.insert("candidate".to_string(), vec![1.]);
        unbalanced.insert("test".to_string(), inner);
        assert!(cpython_report(unbalanced).is_err());
    }
}
