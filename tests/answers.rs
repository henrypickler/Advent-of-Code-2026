use std::process::Command;

fn check(bin_path: &str, expected: &str) {
    let output = Command::new(bin_path)
        .output()
        .expect("Failed to run binary");

    assert!(
        output.status.success(),
        "binary exited with error:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8_lossy(&output.stdout);

    assert_eq!(stdout.trim(), expected);
}


macro_rules! aoc_tests {
    ($($name:ident => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                check(
                    env!(concat!("CARGO_BIN_EXE_", stringify!($name))),
                    $expected,
                );
            }
        )*
    };
}

aoc_tests! {
    day1_p1 => "273992372",
    day1_p2 => "100606968",
    day2_p1 => "3790",
    day2_p2 => "6409",
    day3_p1 => "345",
    day3_p2 => "1525",
    day4_p1 => "8144",
    day4_p2 => "1932",
    day5_p1 => "14502",
    day5_p2 => "41934935",
    day6_p1 => "2458654",
    day6_p2 => "(30, 40)",
    day7_p1 => "13156,13841",
    day8_p1 => "fqphvmkbmfbhvmfq",
    day8_p2 => "mkbqphhbfmkbqpmv",
}