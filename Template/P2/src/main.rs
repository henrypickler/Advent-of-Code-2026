use std::fs;

fn main() {
    let path = "Day 1/P1/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");
}
