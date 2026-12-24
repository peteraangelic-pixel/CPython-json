mod data;
mod report;
use anyhow::{bail, ensure, Context, Result};
use rayon::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Instant;

fn worker_script(rel: &str) -> Result<PathBuf> {
    let relative = PathBuf::from(rel);
    if relative.is_file() {
        return Ok(relative);
    }
    if let Ok(exe) = env::current_exe() {
        for ancestor in exe.ancestors() {
            let candidate = ancestor.join(rel);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    if manifest.is_file() {
        return Ok(manifest);
    }
    bail!("unable to locate {rel}")
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn python_version(python: &str) -> String {
    Command::new(python)
        .arg("-VV")
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn run_worker(
    script_rel: &str,
    bin: &str,
    mode: &str,
    extra: &[&str],
    input: &[u8],
) -> Result<String> {
    let script = worker_script(script_rel)?;
    let mut child = Command::new(bin)
        .arg(script)
        .arg(mode)
        .args(extra)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("starting {bin}"))?;
    let mut stdin = child.stdin.take().context("missing stdin pipe")?;
    // Write on a scoped thread so large outputs cannot deadlock against stdin writes.
    let (write_res, output) = thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(input));
        let output = child.wait_with_output();
        let write_res = writer.join().expect("stdin writer thread panicked");
        (write_res, output)
    });
    let output = output?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("{bin} worker {mode} failed: {}", stderr.trim());
    }
    write_res?;
    Ok(String::from_utf8(output.stdout)?)
}

fn worker(python: &str, mode: &str, extra: &[&str], input: &[u8]) -> Result<String> {
    run_worker("scripts/worker.py", python, mode, extra, input)
}

fn check(main: &str, candidate: &str) -> Result<()> {
    let cases = data::cases();
    cases
        .par_chunks(2048)
        .enumerate()
        .try_for_each(|(batch, items)| -> Result<()> {
            let input = serde_json::to_vec(items)?;
            let before = worker(main, "check", &[], &input)?;
            let after = worker(candidate, "check", &[], &input)?;
            ensure!(
                before.lines().count() == items.len() && after.lines().count() == items.len(),
                "missing results in batch {batch}"
            );
            for (i, (a, b)) in before.lines().zip(after.lines()).enumerate() {
                ensure!(a == b, "case {:?} yielded {a} versus {b}", items[i]);
            }
            Ok(())
        })?;
    println!("{} matching values and error positions", cases.len());
    Ok(())
}

fn rounds(multiple: usize) -> Result<usize> {
    let count = env::var("LAB_ROUNDS").unwrap_or("12".into()).parse()?;
    ensure!(
        count > 0 && count % multiple == 0,
        "LAB_ROUNDS must be a positive multiple of {multiple}"
    );
    Ok(count)
}

fn bench(twitter: &str, out: &str, engines: &[(&str, &str)], catalog: Option<&Path>) -> Result<()> {
    // Each engine occupies every position once per cycle. The four-engine
    // order also balances each ordered pair of consecutive engines.
    let orders: &[&[usize]] = match engines.len() {
        2 => &[&[0, 1], &[1, 0]],
        3 => &[
            &[0, 1, 2],
            &[1, 2, 0],
            &[2, 0, 1],
            &[2, 1, 0],
            &[0, 2, 1],
            &[1, 0, 2],
        ],
        4 => &[&[0, 1, 3, 2], &[1, 2, 0, 3], &[2, 3, 1, 0], &[3, 0, 2, 1]],
        _ => bail!("expected two to four CPython builds"),
    };
    let round_count = rounds(orders.len())?;
    let twitter_bytes = fs::read(twitter)?;
    let mut tasks = data::scanner_documents(Path::new(twitter), catalog)?;
    tasks.extend([
        ("startup_no_site", "pass".into()),
        ("startup_default", "pass".into()),
        ("import_asyncio", "import asyncio".into()),
        (
            "import_cli_stack",
            "import argparse, logging, pathlib, tomllib".into(),
        ),
        ("import_missing", String::new()),
    ]);
    if let Ok(filter) = env::var("LAB_ONLY") {
        let selected: Vec<_> = filter
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if !selected.is_empty() {
            tasks.retain(|(name, _)| selected.contains(name));
            ensure!(!tasks.is_empty(), "LAB_ONLY matched no tasks");
        }
    }
    let mut samples = BTreeMap::<_, BTreeMap<_, Vec<f64>>>::new();
    for round in 0..round_count {
        tasks.rotate_left(1);
        for (name, doc) in &tasks {
            for &index in orders[round % orders.len()] {
                let (label, python) = engines[index];
                let elapsed = if name.starts_with("json_") {
                    worker(python, "loads", &[], doc.as_bytes())?
                        .trim()
                        .parse()?
                } else if *name == "import_missing" {
                    worker(python, "missing", &[], b"")?.trim().parse()?
                } else {
                    let mut times = Vec::new();
                    for _ in 0..6 {
                        let mut command = Command::new(python);
                        if *name == "startup_no_site" {
                            command.arg("-S");
                        }
                        command.arg("-c").arg(doc).stdout(Stdio::null());
                        let start = Instant::now();
                        ensure!(command.status()?.success(), "{name} failed");
                        times.push(start.elapsed().as_secs_f64());
                    }
                    report::median(&times)?
                };
                samples
                    .entry(*name)
                    .or_default()
                    .entry(label)
                    .or_default()
                    .push(elapsed);
            }
        }
    }
    let versions: BTreeMap<_, _> = engines
        .iter()
        .map(|&(label, python)| (label, python_version(python)))
        .collect();
    let meta = json!({
        "rounds": round_count,
        "rayon_threads": rayon::current_num_threads(),
        "os": env::consts::OS,
        "arch": env::consts::ARCH,
        "twitter_bytes": twitter_bytes.len(),
        "twitter_fnv1a64": format!("{:016x}", fnv1a64(&twitter_bytes)),
        "engine_versions": versions,
    });
    let report = json!({
        "meta": meta,
        "engines": engines.iter().copied().collect::<BTreeMap<_, _>>(),
        "seconds": samples,
    });
    fs::write(out, serde_json::to_string_pretty(&report)?)?;
    report::files(&[out])
}

fn paired(
    twitter: &str,
    out: &str,
    python: &str,
    base: &str,
    patched: &str,
    catalog: Option<&Path>,
) -> Result<()> {
    let round_count = rounds(2)?;
    let mut samples = BTreeMap::new();
    for (name, doc) in data::scanner_documents(Path::new(twitter), catalog)? {
        let mut pairs = Vec::new();
        for round in 0..round_count {
            let reverse = round % 2 == 1;
            let modules = if reverse {
                [patched, base]
            } else {
                [base, patched]
            };
            let mut pair: [f64; 2] =
                serde_json::from_str(&worker(python, "paired", &modules, doc.as_bytes())?)?;
            if reverse {
                pair.reverse();
            }
            pairs.push(pair);
        }
        samples.insert(name, pairs);
    }
    fs::write(out, serde_json::to_string_pretty(&samples)?)?;
    report::files(&[out])
}

fn v8_bench(twitter: &str, out: &str, base: &str, candidate: Option<&str>) -> Result<()> {
    let mut engines = vec![("main", base)];
    if let Some(cand) = candidate {
        engines.push(("candidate", cand));
    }
    let round_count = rounds(if engines.len() == 2 { 2 } else { 1 })?;
    let twitter_bytes = fs::read(twitter)?;
    let docs = data::documents(Path::new(twitter))?;
    let mut tasks = Vec::with_capacity(docs.len() * 2);
    for (name, doc) in docs {
        let suffix = name.strip_prefix("json_").unwrap_or(name);
        tasks.push((format!("v8_parse_{suffix}"), "parse", doc.clone()));
        tasks.push((format!("v8_stringify_{suffix}"), "stringify", doc));
    }
    if let Ok(filter) = env::var("LAB_ONLY") {
        let selected: Vec<_> = filter
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if !selected.is_empty() {
            tasks.retain(|(name, _, _)| selected.contains(&name.as_str()));
            ensure!(!tasks.is_empty(), "LAB_ONLY matched no tasks");
        }
    }
    let mut samples = BTreeMap::<String, BTreeMap<String, Vec<f64>>>::new();
    for round in 0..round_count {
        tasks.rotate_left(1);
        for (name, mode, doc) in &tasks {
            let order: &[usize] = if engines.len() == 2 && round % 2 == 1 {
                &[1, 0]
            } else if engines.len() == 2 {
                &[0, 1]
            } else {
                &[0]
            };
            for &index in order {
                let (label, node) = engines[index];
                let elapsed: f64 =
                    run_worker("scripts/worker_v8.js", node, mode, &[], doc.as_bytes())?
                        .trim()
                        .parse()?;
                samples
                    .entry(name.clone())
                    .or_default()
                    .entry(label.to_string())
                    .or_default()
                    .push(elapsed);
            }
        }
    }
    let versions: BTreeMap<_, _> = engines
        .iter()
        .map(|&(label, node)| {
            let info: serde_json::Value =
                run_worker("scripts/worker_v8.js", node, "info", &[], b"")
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or_else(|| json!({"raw": "unknown"}));
            (label, info)
        })
        .collect();
    let meta = json!({
        "rounds": round_count,
        "rayon_threads": rayon::current_num_threads(),
        "os": env::consts::OS,
        "arch": env::consts::ARCH,
        "twitter_bytes": twitter_bytes.len(),
        "twitter_fnv1a64": format!("{:016x}", fnv1a64(&twitter_bytes)),
        "engine_versions": versions,
    });
    let key = if engines.len() == 2 {
        "seconds"
    } else {
        "v8_seconds"
    };
    let report = json!({
        "meta": meta,
        "engines": engines.into_iter().collect::<BTreeMap<_, _>>(),
        key: samples,
    });
    fs::write(out, serde_json::to_string_pretty(&report)?)?;
    if key == "seconds" {
        return report::files(&[out]);
    }
    println!("{out}");
    if let Some(series_map) = report[key].as_object() {
        for (name, engines_map) in series_map {
            if let Some(vals) = engines_map["main"].as_array() {
                let nums: Vec<f64> = vals.iter().filter_map(serde_json::Value::as_f64).collect();
                let med = report::median(&nums)?;
                if med >= 1e-3 {
                    println!("{name} {:.3} ms", med * 1e3);
                } else {
                    println!("{name} {:.3} us", med * 1e6);
                }
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["generate", twitter, out] => data::generate(Path::new(twitter), Path::new(out)),
        ["check", base, patched] => check(base, patched),
        ["bench", twitter, out, base, patched] => bench(
            twitter,
            out,
            &[("main", base), ("candidate", patched)],
            None,
        ),
        ["bench", twitter, out, base, patched, release] => bench(
            twitter,
            out,
            &[("main", base), ("candidate", patched), ("release", release)],
            None,
        ),
        ["pgo-matrix", twitter, out, neither, pgo, lto, both] => bench(
            twitter,
            out,
            &[
                ("main", neither),
                ("pgo", pgo),
                ("lto", lto),
                ("pgo+lto", both),
            ],
            None,
        ),
        ["paired", twitter, out, python, base, patched] => {
            paired(twitter, out, python, base, patched, None)
        }
        ["paired", twitter, out, python, base, patched, catalog] => paired(
            twitter,
            out,
            python,
            base,
            patched,
            Some(Path::new(catalog)),
        ),
        ["scanner-bench", twitter, out, base, patched, catalog] => bench(
            twitter,
            out,
            &[("main", base), ("candidate", patched)],
            Some(Path::new(catalog)),
        ),
        ["scanner-bench", twitter, out, base, swar, catalog, split] => bench(
            twitter,
            out,
            &[("main", base), ("swar", swar), ("split-scalar", split)],
            Some(Path::new(catalog)),
        ),
        ["v8", twitter, out, node] => v8_bench(twitter, out, node, None),
        ["v8", twitter, out, base, cand] => v8_bench(twitter, out, base, Some(cand)),
        ["report", files @ ..] if !files.is_empty() => report::files(files),
        _ => bail!(
            "usage: cpython-json-lab generate TWITTER DIR | check BASE_PY PATCHED_PY | \
             bench TWITTER OUT BASE_PY PATCHED_PY [RELEASE_PY] | \
             pgo-matrix TWITTER OUT NO_FLAGS PGO LTO PGO_LTO | \
             paired TWITTER OUT PY BASE_SO PATCHED_SO [CATALOG] | \
             scanner-bench TWITTER OUT BASE_PY PATCHED_PY CATALOG [SPLIT_PY] | \
             v8 TWITTER OUT BASE_NODE [CAND_NODE] | report FILE..."
        ),
    }
}
