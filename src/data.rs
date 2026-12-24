use anyhow::{ensure, Result};
use rayon::prelude::*;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

fn telemetry(i: usize) -> String {
    json!({
        "id": i,
        "retweet_count": i % 23,
        "temperature": 18.625 + (i % 40) as f64 / 8.0,
        "online": !i.is_multiple_of(11),
        "location": "North warehouse",
        "note": format!("sensor {}", i % 200)
    })
    .to_string()
}

fn write_lines(lines: &[String], file: &Path) -> Result<()> {
    let mut buffer = lines.join("\n");
    buffer.push('\n');
    fs::write(file, buffer)?;
    Ok(())
}

pub fn generate(twitter: &Path, out: &Path) -> Result<()> {
    let source: Value = serde_json::from_slice(&fs::read(twitter)?)?;
    let statuses = source["statuses"]
        .as_array()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| anyhow::anyhow!("expected nonempty statuses"))?;
    let tweets: Vec<_> = statuses.par_iter().map(Value::to_string).collect();
    let telemetry: Vec<_> = (0..16000).into_par_iter().map(telemetry).collect();
    fs::create_dir_all(out)?;
    write_lines(&telemetry, &out.join("telemetry.ndjson"))?;
    let mut batch = tweets.join("\n");
    batch.push('\n');
    fs::write(out.join("twitter.ndjson"), batch.repeat(30))?;
    println!(
        "{} telemetry rows and {} tweet rows",
        telemetry.len(),
        tweets.len() * 30
    );
    Ok(())
}

// The first 12,288 cases exercise every offset, key/value role and strict mode.
pub fn cases() -> Vec<(String, bool)> {
    let tails = [
        "\"",
        "\\\"x\"",
        "\\\\x\"",
        "\\u00e9x\"",
        "\\ud834\\udd20x\"",
        "\\uZZZZx\"",
        "\\q\"",
        "",
        "\\",
        "\\u001",
        "\r\"",
        "\0\"",
        "\x1f\"",
        "é\"",
        "ż\"",
        "🐍\"",
    ];
    let mut cases: Vec<_> = (0..96)
        .into_par_iter()
        .flat_map_iter(|size| {
            let mut group = Vec::new();
            for ch in ["a", "é"] {
                let prefix = ch.repeat(size);
                for tail in tails {
                    for strict in [true, false] {
                        group.push((format!("\"{prefix}{tail}"), strict));
                        group.push((format!("{{\"{prefix}{tail}:1}}"), strict));
                    }
                }
            }
            group
        })
        .collect();
    // Hit each possible byte at all offsets in a word after a long prefix
    // for ASCII values, Latin-1 values, and ASCII object keys.
    for byte in 0..=255u8 {
        let ch = char::from(byte);
        for offset in 0..8 {
            let ascii_prefix = "a".repeat(48 + offset);
            let latin1_prefix = "é".repeat(48 + offset);
            for strict in [true, false] {
                cases.push((format!("\"{ascii_prefix}{ch}tail\""), strict));
                cases.push((format!("\"{latin1_prefix}{ch}tail\""), strict));
                cases.push((format!("{{\"{ascii_prefix}{ch}tail\":1}}"), strict));
            }
        }
    }
    for n in [
        0, 1, 7, 8, 15, 16, 31, 32, 63, 64, 127, 128, 255, 256, 1024, 4096,
    ] {
        for tail in tails {
            for strict in [true, false] {
                cases.push((
                    format!("\"{}\\n{}{tail}", "x".repeat(n), "y".repeat(n)),
                    strict,
                ));
            }
        }
    }
    // Verify non-strict mode continues accurately when a control byte precedes a long run.
    for n in [0, 7, 8, 15, 16, 31, 32, 63, 64] {
        for ctrl in ["\x01", "\x1f", "\t", "\n"] {
            for ch in ["a", "é"] {
                let prefix = ch.repeat(n);
                let suffix = ch.repeat(64);
                cases.push((format!("\"{prefix}{ctrl}{suffix}\""), false));
            }
        }
    }
    // Include mixed strings in addition to the exhaustive boundary cases.
    // A separate seed per case keeps the corpus independent of thread count.
    let alphabet: Vec<_> = "abcdefq\"\\\x01\x1f\r\n\u{80}ÿą🐍".chars().collect();
    let mixed: Vec<_> = (0..5000u64)
        .into_par_iter()
        .map(|seed| {
            let mut state = seed + 1933;
            let mut draw = |bound: usize| {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                (state >> 32) as usize % bound
            };
            let mut document = format!("\"{}", "a".repeat(draw(180)));
            for _ in 0..draw(12) {
                document.push(alphabet[draw(alphabet.len())]);
            }
            document.push_str(tails[draw(tails.len())]);
            (document, draw(2) == 1)
        })
        .collect();
    cases.extend(mixed);
    cases
}

pub fn documents(twitter: &Path) -> Result<Vec<(&'static str, String)>> {
    let api = |seq| json!({"status":"ok","seq":seq,"value":23.625,"active":true});
    let repeated = |s: &str, n, count| serde_json::to_string(&vec![s.repeat(n); count]);
    let fields: Vec<_> = (0..1200).map(api).collect();
    let mut state = 42u64;
    let numbers: Vec<_> = (0..4000)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 11) as f64 / (1u64 << 53) as f64
        })
        .collect();
    let mut len_state = 99u64;
    let mixed_lengths: Vec<String> = (0..2000)
        .map(|i| {
            len_state = len_state.wrapping_mul(6364136223846793005).wrapping_add(1);
            let len = (len_state >> 32) as usize % 257;
            if i % 3 == 0 {
                "é".repeat(len)
            } else {
                "x".repeat(len)
            }
        })
        .collect();
    let twitter = fs::read_to_string(twitter)?;
    ensure!(!twitter.is_empty(), "empty sample");
    Ok(vec![
        ("json_small", api(3).to_string()),
        ("json_short_fields", serde_json::to_string(&fields)?),
        ("json_mixed_lengths", serde_json::to_string(&mixed_lengths)?),
        ("json_numbers", serde_json::to_string(&numbers)?),
        (
            "json_ascii_text",
            repeated(
                "The temperature reading was successfully reported by the sensor. ",
                15,
                70,
            )?,
        ),
        ("json_latin1_text", repeated("mesure café à côté ", 60, 70)?),
        ("json_wide_text", repeated("zażółć gęślą jaźń 🐍 ", 50, 70)?),
        (
            "json_escaped_text",
            repeated("quote:\" slash:\\ tab:\t\n", 40, 55)?,
        ),
        ("json_twitter", twitter),
    ])
}
pub fn scanner_documents(
    twitter: &Path,
    catalog: Option<&Path>,
) -> Result<Vec<(&'static str, String)>> {
    let mut cases = documents(twitter)?;
    if let Some(path) = catalog {
        let catalog = fs::read_to_string(path)?;
        ensure!(!catalog.is_empty(), "empty catalog");
        let bmp = "zażółć gęślą jaźń — Καλημέρα ".repeat(35);
        cases.push(("json_bmp_text", serde_json::to_string(&vec![bmp; 70])?));
        cases.push(("json_citm_catalog", catalog));
    }
    Ok(cases)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_order_is_independent_of_parallelism() {
        let generate = |threads| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap()
                .install(cases)
        };
        let cases = generate(1);
        assert_eq!(cases.len(), 30_160);
        assert_eq!(cases, generate(3));
    }
}
