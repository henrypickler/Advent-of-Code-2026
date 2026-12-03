use std::{collections::HashMap, fs};

fn main() {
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
    println!("Counts: {letters_count:?}");

    let mut current_pos = 0;
    let pattern = "roygbv";
    let pattern_chars: Vec<_> = pattern.chars().collect();
    let mut moves: Vec<char> = Vec::new();
    while letters_count.iter().any(|v| *v.1 > 0) {
        let pattern_pos = current_pos % pattern.len();
        //println!("At {current_pos} and counts {letters_count:?}");
        
        // The best letter is the current letter, otherwise its the one before it, otherwise the one before it (and so on)...
        for i in 0..pattern.len() {
            let best_candidate_pos = (current_pos - i) % pattern.len();
            let best_candidate = pattern_chars[best_candidate_pos];
            if *letters_count.get(&best_candidate).unwrap_or(&0) > 0 {
                let dist = (pattern.len() - i);
                //println!("Found the best candidate {best_candidate} at a distance of {dist}");
                current_pos += dist;
                letters_count.entry(best_candidate).and_modify(|v| *v-=1);
                moves.push(best_candidate);
                break;
            }
        }
    }
    println!("{letters_count:?}");
    let moves_str = moves.into_iter().collect::<String>();
    println!("Moved a total of: {current_pos} and final path was {moves_str}");
}