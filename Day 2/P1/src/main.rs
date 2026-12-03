use std::fs;

fn main() {
    let path = "Day 2/P1/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");

    let pattern = "roygbv";
    let pattern_len = pattern.len();
    let mut pos = 0;
    for letter in data.chars() {
        let n = pattern.find(letter).expect("Letter is not in pattern");
        let pos_in_pattern = pos % pattern_len;
        let mut delta = 0;
        if n > pos_in_pattern {
            delta = n - pos_in_pattern;
        } else {
            delta = (pattern_len - pos_in_pattern) + n;
        }
        pos += delta;
        println!("Got {letter}, moved {delta} now at {pos}");
    }
    println!("{pos}");
}