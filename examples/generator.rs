// End-to-end time, including process startup and writing both files to disk.
use anyhow::{ensure, Result};
use std::fs;
use std::process::Command;
use std::time::Instant;

fn main() -> Result<()> {
    let lab = "target/release/cpython-json-lab";
    let mut legacy = Command::new("python3");
    legacy.arg("work/legacy/deliverables/make_corpora.py");
    let rust = |threads: &str| {
        let mut cmd = Command::new(lab);
        cmd.env("RAYON_NUM_THREADS", threads).args([
            "generate",
            "work/simdjson/jsonexamples/twitter.json",
            "work/generator",
        ]);
        cmd
    };
    let mut commands = [legacy, rust("1"), rust("2")];
    let order = [
        [0, 1, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
        [0, 2, 1],
        [1, 0, 2],
    ];
    println!("round,python_ms,rust_1_ms,rust_2_ms");
    for i in 0..=12 {
        let mut timings = [0.; 3];
        for variant in order[i % 6] {
            let start = Instant::now();
            let output = commands[variant].output()?;
            timings[variant] = start.elapsed().as_secs_f64() * 1000.;
            ensure!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            if variant != 0 {
                for name in ["telemetry.ndjson", "twitter.ndjson"] {
                    ensure!(
                        fs::read(format!("work/legacy/results/{name}"))?
                            == fs::read(format!("work/generator/{name}"))?,
                        "{name} differs"
                    );
                }
            }
        }
        if i > 0 {
            println!(
                "{},{:.3},{:.3},{:.3}",
                i, timings[0], timings[1], timings[2]
            );
        }
    }
    Ok(())
}
