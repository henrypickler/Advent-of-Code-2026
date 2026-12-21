use std::fs;
use log::debug;


fn solve(seed: &str, start: usize, length: usize) -> String {
    let mut pos = 0;
    let mut size = 1;
    let mut data = seed.to_string();

    while data.len() < start + length {
        debug!("Starting step {size}");
        let part = data.get(pos..(pos+size)).unwrap().chars().rev().collect::<String>();
        debug!("Got {part} and pushing onto string");
        data.push_str(&part);
        debug!("String: {data}");

        size += 1;
        pos += 1;
    }


    data.get((start-1)..(start+length-1)).unwrap().to_string()
}

fn main() {
    env_logger::init();

    // Small input
    //let answer = solve("abcde", 60, 8);
    // Actual input
    let answer = solve("qkbfmvhp", 1453, 16);
    println!("{answer}");
}
