use anyhow::Result;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;
use std::str::FromStr;

fn main() -> Result<()> {
    let f = File::open("./input/day_1.txt")?;
    let mut reader = BufReader::new(f);

    let mut counts = HashMap::<i64, i64>::new();

    let mut most_common = Vec::<i64>::new();

    for line in reader.lines() {
        let l = line.unwrap();
        if l.is_empty() {
            continue;
        }
        let number = i64::from_str(&l).unwrap();
        counts
            .entry(number)
            .and_modify(|count| *count += 1)
            .or_insert(1);

        if most_common.contains(&number) {
            continue;
        }

        if most_common.len() < 3 {
            most_common.push(number);
        } else {
            for item in most_common.iter_mut() {
                let current_count = counts.get(&number);
                let compare_count = counts.get(item);

                if current_count > compare_count {
                    *item = number;
                    break;
                }
            }
        }
    }

    println!("{:?}", most_common);

    let total = most_common[0] * most_common[1] * most_common[2];

    println!("{}", total);

    Ok(())
}
