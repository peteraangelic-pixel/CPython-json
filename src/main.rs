mod data;
mod report;
use anyhow::{bail, ensure, Context, Result};
use rayon::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Instant;

fn worker(python: &str, mode: &str, extra: &[&str], input: &[u8]) -> Result<String> {
    let mut child = Command::new(python)
        .args(["scripts/worker.py", mode])
        .args(extra)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .with_context(|| format!("starting {python}"))?;
    // The worker consumes all input before writing its first result.
    let write = child.stdin.take().unwrap().write_all(input);
    let output = child.wait_with_output()?;
    ensure!(output.status.success(), "{python} worker {mode} failed");
    write?;
    Ok(String::from_utf8(output.stdout)?)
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

fn rounds() -> Result<usize> {
    let count = env::var("LAB_ROUNDS").unwrap_or("12".into()).parse()?;
    ensure!(
        count > 0 && count % 6 == 0,
        "LAB_ROUNDS must be a positive multiple of six"
    );
    Ok(count)
}

fn bench(
    twitter: &str,
    out: &str,
    main: &str,
    candidate: &str,
    release: Option<&str>,
) -> Result<()> {
    let mut engines = vec![("main", main), ("candidate", candidate)];
    if let Some(path) = release {
        engines.push(("release", path));
    }
    let mut tasks = data::documents(Path::new(twitter))?;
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
    let mut samples = BTreeMap::<_, BTreeMap<_, Vec<f64>>>::new();
    let orders = [
        [0, 1, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
        [0, 2, 1],
        [1, 0, 2],
    ];
    for round in 0..rounds()? {
        tasks.rotate_left(1);
        for (name, doc) in &tasks {
            for index in orders[round % 6] {
                let Some(&(label, python)) = engines.get(index) else {
                    continue;
                };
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
    let report =
        json!({"engines":engines.into_iter().collect::<BTreeMap<_,_>>(),"seconds":samples});
    fs::write(out, serde_json::to_string_pretty(&report)?)?;
    report::files(&[out])
}

fn paired(twitter: &str, out: &str, python: &str, base: &str, patched: &str) -> Result<()> {
    let mut samples = BTreeMap::new();
    for (name, doc) in data::documents(Path::new(twitter))? {
        let mut pairs = Vec::new();
        for round in 0..rounds()? {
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

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["generate", twitter, out] => data::generate(Path::new(twitter), Path::new(out)),
        ["check", base, patched] => check(base, patched),
        ["bench", twitter, out, base, patched] => bench(twitter, out, base, patched, None),
        ["bench", twitter, out, base, patched, release] => {
            bench(twitter, out, base, patched, Some(release))
        }
        ["paired", twitter, out, python, base, patched] => {
            paired(twitter, out, python, base, patched)
        }
        ["report", files @ ..] if !files.is_empty() => report::files(files),
        _ => bail!(
            "usage: cpython-json-lab generate TWITTER DIR | check BASE_PY PATCHED_PY | \
             bench TWITTER OUT BASE_PY PATCHED_PY [RELEASE_PY] | \
             paired TWITTER OUT PY BASE_SO PATCHED_SO | report FILE..."
        ),
    }
}
