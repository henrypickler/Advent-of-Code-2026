use std::fs;
use log::debug;


fn solve() -> String {
    let path = "Day N/P1/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");

    return "".to_string()
}

fn main() {
    env_logger::init();

    let answer = solve();
    println!("{answer}");
}
