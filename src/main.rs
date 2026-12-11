use std::fs::File;
use std::io::BufReader;
use std::str::FromStr;
use std::collections::HashMap;
use anyhow::Result;
use std::io::prelude::*;

fn main() -> Result<()> {
    let f= File::open("./input/day_1.txt")?;
    let mut reader = BufReader::new(f);

    let mut list : Vec<i64> = Vec::new();


    let mut counts = HashMap::<i64, i64>::new();

    for line in reader.lines(){
        let l = line.unwrap();
        if l.is_empty(){
            continue
        }
        let number = i64::from_str(&l).unwrap();
        counts.entry(number).and_modify(|count| *count+=1).or_insert(1);
        list.push(number);
    }



    println!("{:?}", counts);

    Ok(())

}
