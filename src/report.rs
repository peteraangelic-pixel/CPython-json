use anyhow::{bail, ensure, Context, Result};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::fs;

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

fn comparison(pairs: &[[f64; 2]]) -> Result<String> {
    ensure!(
        pairs.iter().flatten().all(|x| *x > 0. && x.is_finite()),
        "invalid timing"
    );
    let changes: Vec<_> = pairs.iter().map(|[a, b]| 100. * (1. - b / a)).collect();
    let wins = changes.iter().filter(|x| **x > 0.).count();
    Ok(format!(
        "{:+.2}% time saved, {wins}/{} wins",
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
        let candidate = series.get("candidate").context("missing candidate")?;
        ensure!(
            series.values().all(|samples| samples.len() == base.len()
                && samples.iter().all(|v| *v > 0. && v.is_finite())),
            "invalid or unbalanced series {name}"
        );
        let pairs: Vec<_> = base.iter().zip(candidate).map(|(&a, &b)| [a, b]).collect();
        lines.push_str(&format!("{name} {}", comparison(&pairs)?));
        for (engine, values) in series {
            lines.push_str(&format!(" {engine}={:.3} us", median(&values)? * 1e6));
        }
        lines.push('\n');
    }
    Ok(lines)
}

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
    let mut series = BTreeMap::<String, BTreeMap<usize, f64>>::new();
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
                .insert(round, ns)
                .is_none(),
            "duplicate round {round}"
        );
    }
    ensure!(series.len() == 4, "expected four engines");
    let mut output = String::new();
    let scratch = series.get("yyjson_scratch").context("missing scratch")?;
    for name in ["yyjson", "yyjson_pool", "simdjson_dom", "yyjson_scratch"] {
        let times = series.get(name).context("missing engine")?;
        ensure!(times.keys().copied().eq(0..12), "incomplete series {name}");
        output.push_str(&format!(
            "{name} {:.2} ns/row",
            median(&times.values().copied().collect::<Vec<_>>())?
        ));
        if name != "yyjson_scratch" {
            let pairs: Vec<_> = times
                .iter()
                .map(|(i, &t)| Ok([t, *scratch.get(i).context("missing pair")?]))
                .collect::<Result<_>>()?;
            output.push_str(&format!(" vs scratch {}", comparison(&pairs)?));
        }
        output.push('\n');
    }
    Ok(output)
}

fn summarize(path: &str) -> Result<String> {
    let bytes = fs::read(path)?;
    if path.ends_with(".csv") {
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
        assert!(ndjson_report(include_bytes!("../results/ndjson-telemetry.csv")).is_ok());
        assert!(ndjson_report(
            b"round,engine,rows,seconds,ns_per_row,fallbacks\n0,yyjson,1,1,1000000000,0\n"
        )
        .is_err());
    }
    #[test]
    fn pairs_before_reducing() {
        assert_eq!(
            comparison(&[[2., 1.], [100., 110.]]).unwrap(),
            "+20.00% time saved, 1/2 wins"
        );
    }
}
