use std::{collections::HashMap, fs};
use log::debug;

fn main() {
    env_logger::init();

    let path = "Day 2/P2/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");

    let mut letters_count: HashMap<char, u32> = data.chars().fold(
        HashMap::new(),
        |mut counts, val| {
            counts
                .entry(val)
                .and_modify(|v| {*v+=1})
                .or_insert(1);
            counts
            }
    );
    debug!("Counts: {letters_count:?}");

    let mut current_pos = 0;
    let pattern = "roygbv";
    let pattern_chars: Vec<_> = pattern.chars().collect();
    let mut moves: Vec<char> = Vec::new();
    while letters_count.values().any(|&v| v > 0) {
        // The best letter is the current letter, otherwise its the one before it, otherwise the one before it (and so on)...
        let (left, right) = pattern_chars.split_at(current_pos % pattern.len() + 1);
        let candidates = left.iter().rev().chain(right.iter().rev());
        for (i, &best_candidate) in candidates.enumerate() {
            if *letters_count.get(&best_candidate).unwrap_or(&0) > 0 {
                let dist = pattern.len() - i;
                current_pos += dist;
                letters_count.entry(best_candidate).and_modify(|v| *v-=1);
                moves.push(best_candidate);
                break;
            }
        }
    }
    debug!("{letters_count:?}");
    let moves_str = moves.into_iter().collect::<String>();
    debug!("Moved a total of: {current_pos} and final path was {moves_str}");
    println!("{current_pos}");
}