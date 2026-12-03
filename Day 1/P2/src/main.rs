use std::{collections::HashMap, fs};
use log::debug;

fn main() {
    env_logger::init();

    let path = "Day 1/P1/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");
    let lines = data.lines();

    let mut counts: HashMap<u32, u32> = HashMap::new();
    for line in lines {
        let n = line.parse::<u32>().expect("Didn't get a number");
        counts.entry(n).and_modify(|c| {*c+=1}).or_insert(1);
    }

    let mut biggest_counts: Vec<_> = 
        counts
        .iter()
        .map(|(&key, &val)| (key, val))
        .collect();

    biggest_counts.sort_by_key(|a| a.1);

    debug!("{biggest_counts:?}");
    
    let multiplication: u32 = biggest_counts[0].0
        * biggest_counts[1].0
        * biggest_counts[2].0;
    println!("{multiplication}");
}
