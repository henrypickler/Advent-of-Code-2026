use std::fs;

fn main() {
    let path = "Day N/PN/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");
}
