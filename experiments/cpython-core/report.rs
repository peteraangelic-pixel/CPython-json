use rayon::prelude::*;
use std::collections::BTreeMap;
use std::fs;

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let half = values.len() / 2;
    (values[half] + values[(values.len() - 1) / 2]) / 2.
}

fn main() {
    for version in ["main", "release"] {
        let data = [11, 22, 33]
            .par_iter()
            .map(|seed| {
                let path = format!("{version}-{seed}.csv");
                let input = fs::read_to_string(path).unwrap();
                let mut rows = BTreeMap::new();
                for line in input.lines().skip(1) {
                    let v: Vec<_> = line.split(',').collect();
                    assert_eq!(v.len(), 6);
                    assert_eq!(v[0], seed.to_string());
                    let key = (
                        v[2].to_owned(),
                        v[3].to_owned(),
                        v[1].parse::<usize>().unwrap(),
                    );
                    assert!(rows.insert(key, v[4].parse::<f64>().unwrap()).is_none());
                }
                assert_eq!(rows.len(), 12 * 12);
                rows
            })
            .collect::<Vec<_>>();
        println!("{version}: medians per item (ns), median paired ratio relative to one type, slower rounds");
        for op in ["attr", "method", "control"] {
            for group in ["one", "two", "four", "blocked"] {
                let mut times = Vec::new();
                let mut ratios = Vec::new();
                for rows in &data {
                    for round in 0..12 {
                        let time = rows[&(op.into(), group.into(), round)];
                        times.push(time);
                        ratios.push(time / rows[&(op.into(), "one".into(), round)]);
                    }
                }
                let slower = ratios.iter().filter(|&&r| r > 1.).count();
                println!(
                    "{op:8} {group:8} {:6.2} {:5.2}x {slower:2}/36",
                    median(times),
                    median(ratios)
                );
            }
        }
    }
}
