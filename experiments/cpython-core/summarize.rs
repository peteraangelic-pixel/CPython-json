use std::collections::BTreeMap;
use std::env;
use std::error::Error;
use std::fs;
use std::process::Command;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let input = args
        .next()
        .ok_or("expected an executable or --symbols TABLE")?;
    let table = if input == "--symbols" {
        fs::read_to_string(args.next().ok_or("expected a symbol table path")?)?
    } else {
        let output = Command::new("nm")
            .args(["-nS", "--defined-only", &input])
            .output()?;
        if !output.status.success() {
            return Err("nm failed".into());
        }
        String::from_utf8(output.stdout)?
    };
    let mut symbols = Vec::new();
    for line in table.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        if let [address, size, "t" | "T", name] = fields.as_slice() {
            symbols.push((
                u64::from_str_radix(address, 16)?,
                u64::from_str_radix(size, 16)?,
                *name,
            ));
        }
    }
    symbols.sort_unstable_by_key(|&(address, _, _)| address);
    for path in args {
        let data = fs::read(&path)?;
        let base = u64::from_le_bytes(data.get(..8).ok_or("bad header")?.try_into()?);
        let chunks = data[8..].chunks_exact(2);
        if !chunks.remainder().is_empty() {
            return Err("truncated sample profile".into());
        }
        let mut totals: BTreeMap<&str, u64> = BTreeMap::new();
        let mut samples_in_main = 0;
        for (i, pair) in chunks.enumerate() {
            let count = u64::from(u16::from_le_bytes(pair.try_into()?));
            if count == 0 {
                continue;
            }
            samples_in_main += count;
            let position = base + (i as u64) * 2;
            let previous = symbols.partition_point(|&(address, _, _)| address <= position);
            let name = match previous.checked_sub(1).map(|p| symbols[p]) {
                Some((start, size, name)) if position - start < size => name,
                _ => "(unmapped in executable)",
            };
            *totals.entry(name).or_default() += count;
        }
        let mut by_weight: Vec<_> = totals.into_iter().collect();
        by_weight.sort_unstable_by_key(|&(_, count)| std::cmp::Reverse(count));
        println!("{path} — {samples_in_main} samples in CPython executable");
        for (symbol, count) in by_weight.into_iter().take(12) {
            println!(
                "{:5.1}% {count:4} {symbol}",
                100. * count as f64 / samples_in_main as f64
            );
        }
    }
    Ok(())
}
