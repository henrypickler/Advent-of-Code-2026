use std::{collections::HashSet};
use log::debug;


#[derive(Clone, Copy, Debug)]
enum MicrowaveOperations {
    PushDigit(u32),
    Multiply(u32),
    DivFloor(u32),
    ReplaceDigits((char, char)),
    ToOctal,
    Backspace
}

impl MicrowaveOperations {
    pub fn apply(self, x: u32) -> u32 {
        match self {
            MicrowaveOperations::PushDigit(y) => x*10 + y,
            MicrowaveOperations::Multiply(y) => x*y,
            MicrowaveOperations::DivFloor(y) => x/y,
            MicrowaveOperations::ReplaceDigits((from, to)) => {
                let res = x
                    .to_string()
                    .replace(from, &to.to_string());
                res.parse::<u32>().expect("Expected valid number")
            },
            MicrowaveOperations::ToOctal => {
                format!("{:o}", x).parse::<u32>().expect("Did not get a valid integer")
            },
            MicrowaveOperations::Backspace => x/10,
        }
    }
}


fn solve() -> String {
    // I'll just put the available operations directly since they are few
    // Small [9] [*9] [/2] [1->9] [oct] [bksp]
    // let available_operations = [
    //     MicrowaveOperations::PushDigit(9),
    //     MicrowaveOperations::Multiply(9),
    //     MicrowaveOperations::DivFloor(2),
    //     MicrowaveOperations::ReplaceDigits(('1', '9')),
    //     MicrowaveOperations::ToOctal,
    //     MicrowaveOperations::Backspace
    // ];

    // Big [0->7] [/2] [1] [*8] [1->9] [oct] [*7] [bksp] [3]
    let available_operations = [
        MicrowaveOperations::ReplaceDigits(('0', '7')),
        MicrowaveOperations::DivFloor(2),
        MicrowaveOperations::PushDigit(1),
        MicrowaveOperations::Multiply(8),
        MicrowaveOperations::ReplaceDigits(('1', '9')),
        MicrowaveOperations::ToOctal,
        MicrowaveOperations::Multiply(7),
        MicrowaveOperations::Backspace,
        MicrowaveOperations::PushDigit(3)
    ];

    // Then we evaluate all possible combinations

    // We will store all seen values in a hashset
    let mut all_seen_values: HashSet<u32> = HashSet::new();
    // We need to know the values seen in the previous iteration
    let mut previous_values: HashSet<u32> = HashSet::new();
    previous_values.insert(0);

    let mut i = 0;
    loop {
        let mut seen_values: HashSet<u32> = HashSet::new();
        for &val in &previous_values {
            for op in available_operations {
                let mut result = op.apply(val);
                if result >= 10_000 {
                    result = val;
                }
                let already_in = seen_values.contains(&result);
                if !already_in {
                    seen_values.insert(result);
                    debug!{"Added {op:?} on val {val} and got {result}"};
                }
            }
        }

        all_seen_values.extend(seen_values.iter());
        if seen_values.intersection(&previous_values).collect::<Vec<&u32>>().len() == seen_values.len() {
            debug!("No new numbers at iteration {i}");
            break
        }
        previous_values = seen_values;
        debug!("Now next iteration with digits {previous_values:?}\n");
        i += 1;
    }

    let result: u32 = all_seen_values.iter().sum();

    result.to_string()
}

fn main() {
    env_logger::init();

    let answer = solve();
    println!("{answer}");
}
