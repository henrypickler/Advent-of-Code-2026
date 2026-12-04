use std::{collections::{HashSet}, fs};
use log::debug;

const TREE_SYMBOL: char = '#';

fn _build_tree_hashset(data: &str) -> HashSet<(isize, isize)> {
    let mut trees: HashSet<(isize, isize)> = HashSet::new();
    for (y, line) in data.lines().enumerate() {
        for (x, char) in line.chars().enumerate() {
            if char == TREE_SYMBOL {
                trees.insert((x as isize, y as isize));
            }
        }
    }
    trees
}


fn solve() -> String {
    let path = "Day 3/P2/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");
    // We'll do the direct approach: loop over all #
    // For this we'll first store all # positions in a Hashset
    let trees = _build_tree_hashset(&data);

    // Since we may be checking duplicates, we build a hashset of the seen squares do deduplicate
    let mut squares: HashSet<[(isize, isize); 4]> = HashSet::new();
    // Now we can loop over each tree and check if any of them have a corresponding square
    for &(x1, y1) in trees.iter() {
        // We need to check if any other tree can form a valid (possibly rotated) square
        for &(x2, y2) in trees.iter() {
            if (x2 == x1) & (y2 == y1) {continue}
            // With one line segment there can be two possible squares. We only check one, because the other
            // should already be covered by previous points.
            let dx = x2 - x1;
            let dy = y2 - y1;
            let x3 = x1 - dy;
            let y3 = y1 + dx;
            let x4 = x3 + dx;
            let y4 = y3 + dy;

            debug!("Checking ({x1}, {y1}), ({x2}, {y2}), ({x3}, {y3}), ({x4}, {y4})");

            if trees.contains(&(x3, y3))
                & trees.contains(&(x4, y4)) {
                    let mut points = [
                        (x1, y1),
                        (x2, y2),
                        (x3, y3),
                        (x4, y4)
                    ];
                    points.sort();
                    squares.insert(points);
            }

        }
    }

    debug!("{squares:?}");
    squares.len().to_string()
}

fn main() {
    env_logger::init();

    let answer = solve();
    println!("{answer}");
}
