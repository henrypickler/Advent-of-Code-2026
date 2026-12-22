use log::debug;


fn find_at(seed_size: usize, pos: usize) -> usize {
    /*
    At the N-th (starting at 1) step the string grows by N. It is an arithmetic
    progression. So we can find out which step it came from by finding out which
    steps bound the position. The n-th step that bounds is found by using
    the n-th term expression for an arithmetic progression.
    */
    let fill_pos = (pos - seed_size) as f64;
    let n = (((9.0 + 8.0 * (fill_pos - 1.0)).sqrt() - 3.0)/2.0).floor() + 1.0;
    let sequence_start_idx = ((n+1.0)*(n+2.0))/2.0 - 1.0;
    let target_pos = (sequence_start_idx + n - fill_pos) as usize;
    debug!("{pos}, {fill_pos}, {n}, {sequence_start_idx}, {target_pos}");
    target_pos
}

fn solve(seed: &str, start: usize, length: usize) -> String {
    let mut chars = Vec::new();
    let seed_size = seed.len();
    let seed_chars = seed.chars().collect::<Vec<char>>();
    debug!("Seed size {seed_size}");
    for i in (start-1)..(start+length-1) {
        debug!("Finding {i}");
        let mut n = i;
        while n >= seed_size {
            n = find_at(seed_size, n);
            debug!("Got {n}");
        }
        chars.push(seed_chars[n]);
    }

    let resp = chars.iter().collect::<String>();
    resp
}

fn main() {
    env_logger::init();

    // Example
    //let answer = solve("abcde", 100000000000060, 8);
    let answer = solve("qkbfmvhp", 100000000000000+1453, 16);
    println!("{answer}");
}
