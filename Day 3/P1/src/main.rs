use std::{collections::{HashSet}, cmp::max, fs};
use log::debug;

const TREE_SYMBOL: char = '#';

fn _build_tree_hashset(data: &String) -> (HashSet<(usize, usize)>, usize, usize) {
    let mut trees: HashSet<(usize, usize)> = HashSet::new();
    let mut max_x = 0;
    let mut max_y = 0;
    for (y, line) in data.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == TREE_SYMBOL {
                trees.insert((x, y));
                max_x = max(x, max_x);
                max_y = max(y, max_y);
            }
        }
    }
    (trees, max_x, max_y)
}


fn solve() -> String {
    let path = "Day 3/P1/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");
    // I'll do the direct approach: loop over all #
    // For this I'll first store all # positions in a Hashset
    let (trees, max_x, max_y) = _build_tree_hashset(&data);
    let max_size = max(max_x, max_y)+1;

    // Now I can loop over each tree and check if any of them have a corresponding square
    let mut total_squares = 0;
    for (x, y) in trees.iter() {
        debug!("Checking ({x}, {y})");
        for i in 1..(max_size) {
            debug!("Checking size {i}");
            if trees.contains(&(x+i, *y))
                & trees.contains(&(*x, y+i))
                & trees.contains(&(x+i, y+i))
            {
                total_squares += 1;
            }
        }
    }

    return total_squares.to_string()
}

fn main() {
    env_logger::init();

    let answer = solve();
    println!("{answer}");
}
