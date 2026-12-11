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
    let mut least_common = Vec::<i64>::new();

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

        if !most_common.contains(&number) {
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
    }

    for (key, value) in counts.clone().into_iter() {
        if least_common.len() < 3 {
            least_common.push(key);
        } else {
            for item in least_common.iter_mut() {
                let compare_count = counts.get(item).unwrap();

                if value < *compare_count {
                    *item = key;
                    break;
                }
            }
        }
    }
    let mut count_vec: Vec<(&i64, &i64)> = counts.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));
    let length = count_vec.len();



    println!("most: {:?}", most_common);
    println!("least: {:?}", least_common);

    let most_total = most_common[0] * most_common[1] * most_common[2];
    let least_total = count_vec[length-1].0 * count_vec[length-2].0 * count_vec[length-3].0;

    println!("most: {}", most_total);
    println!("least: {}", least_total);

    println!("{:?}", count_vec);
    Ok(())
}
