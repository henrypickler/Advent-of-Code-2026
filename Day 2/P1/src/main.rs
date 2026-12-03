use std::fs;
use log::debug;

fn main() {
    env_logger::init();

    let path = "Day 2/P1/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");

    let pattern = "roygbv";
    let pattern_len = pattern.len();
    let mut pos = 0;
    for letter in data.trim().chars() {
        let n = pattern.find(letter).expect("Letter is not in pattern");
        let pos_in_pattern = pos % pattern_len;
        let delta = if n > pos_in_pattern {
            n - pos_in_pattern
        } else {
            (pattern_len - pos_in_pattern) + n
        };
        pos += delta;
        debug!("Got {letter}, moved {delta} now at {pos}");
    }

    println!("{pos}");
}