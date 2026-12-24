use rayon::prelude::*;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::Command;

const CASES: [&str; 8] = [
    "one",
    "two",
    "four",
    "grouped",
    "richards",
    "richards_super",
    "comprehensions",
    "deltablue",
];
const ROUNDS: usize = 12;

struct Sample {
    time_ns: f64,
    opcode: String,
}

fn sample(python: &str, case: &str, benchmarks: &str) -> Result<Sample, Box<dyn Error>> {
    let output = Command::new(python)
        .env("PYTHONHASHSEED", "0")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("attribute-cache/worker.py"))
        .args([case, benchmarks])
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "{python} {case}: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let stdout = std::str::from_utf8(&output.stdout)?;
    let (time, opcode) = stdout
        .trim()
        .split_once(' ')
        .ok_or("invalid worker output")?;
    let time_ns = time.parse::<f64>()?;
    if !time_ns.is_finite() || time_ns <= 0. {
        return Err("invalid measurement".into());
    }
    Ok(Sample {
        time_ns,
        opcode: opcode.to_owned(),
    })
}

fn percentile(values: &mut [f64], fraction: f64) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let at = (values.len() - 1) as f64 * fraction;
    let low = at.floor() as usize;
    let high = at.ceil() as usize;
    values[low] + (values[high] - values[low]) * at.fract()
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [base, candidate, benchmarks, csv] = args.as_slice() else {
        return Err("usage: bench-attributes BASE CANDIDATE BENCHMARKS OUTPUT.csv".into());
    };
    let mut csv = BufWriter::new(File::create(csv)?);
    writeln!(csv, "case,round,build,ns_per_workload,opcode")?;
    let mut results = vec![Vec::new(); CASES.len()];
    for round in 0..ROUNDS {
        for index in 0..CASES.len() {
            let index = (index + round) % CASES.len();
            let case = CASES[index];
            let (before, after) = if round % 2 == 0 {
                (
                    sample(base, case, benchmarks)?,
                    sample(candidate, case, benchmarks)?,
                )
            } else {
                let after = sample(candidate, case, benchmarks)?;
                (sample(base, case, benchmarks)?, after)
            };
            for (name, sample) in [("base", &before), ("candidate", &after)] {
                writeln!(
                    csv,
                    "{case},{round},{name},{},{}",
                    sample.time_ns, sample.opcode
                )?;
            }
            results[index].push((before.time_ns, after.time_ns));
        }
    }
    csv.flush()?;
    let summaries: Vec<_> = results
        .into_par_iter()
        .zip(CASES)
        .map(|(pairs, case)| {
            let mut changes: Vec<_> = pairs.iter().map(|(a, b)| 100. * (1. - b / a)).collect();
            let wins = changes.iter().filter(|&&change| change > 0.).count();
            let median = percentile(&mut changes, 0.5);
            let iqr = percentile(&mut changes, 0.75) - percentile(&mut changes, 0.25);
            format!("{case:15} {median:+6.2}% time saved, IQR {iqr:.2} pp, {wins}/{ROUNDS} wins")
        })
        .collect();
    for summary in summaries {
        println!("{summary}");
    }
    Ok(())
}
