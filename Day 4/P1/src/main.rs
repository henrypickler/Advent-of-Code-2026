use std::fs;
use log::debug;


#[derive(Copy, Clone, PartialEq, Debug)]
enum BarcodeUnit {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Wildcard
}

impl BarcodeUnit {
    fn matches(self, other: Self) -> bool {
        (self == BarcodeUnit::Wildcard) 
            || (other == BarcodeUnit::Wildcard) 
            || self == other
    }

    fn merge(self, other: Self) -> Result<Self, bool> {
        if !self.matches(other) {return Err(false)}
        // If one of them is a wildcard return the other
        if self == BarcodeUnit::Wildcard {return Ok(other)}
        if other == BarcodeUnit::Wildcard {return Ok(self)}
        // Otherwise, if they matched they must be the same symbol
        Ok(self)
    }
}

impl TryFrom<char> for BarcodeUnit {
    type Error = char;

    fn try_from(ch: char) -> Result<Self, Self::Error> {
        match ch {
            'r' => Ok(BarcodeUnit::Red),
            'o' => Ok(BarcodeUnit::Orange),
            'y' => Ok(BarcodeUnit::Yellow),
            'g' => Ok(BarcodeUnit::Green),
            'b' => Ok(BarcodeUnit::Blue),
            'v' => Ok(BarcodeUnit::Violet),
            '?' => Ok(BarcodeUnit::Wildcard),
            other => Err(other),
        }
    }
}

#[derive(PartialEq, Debug)]
struct BarcodeTemplate {
    units: Vec<BarcodeUnit>
}

impl BarcodeTemplate {
    fn matches(&self, other: &Self) -> bool {
        if self.units.len() != other.units.len() {
            return false
        }
        for i in 0..self.units.len() {
            if !self.units[i].matches(other.units[i]) {
                return false
            }
        }

        true
    }

    fn merge(&self, other: &Self) -> Result<Self, bool> {
        if !self.matches(other) {return Err(false)}
        let mut merged_units = Vec::new();
        for i in 0..self.units.len() {
            merged_units.push(self.units[i].merge(other.units[i]).expect("Unrecheable"))
        }
        Ok(BarcodeTemplate{ units: merged_units})
    }
}

impl TryFrom<&str> for BarcodeTemplate {
    type Error = usize;

    fn try_from(template_str: &str) -> Result<Self, Self::Error> {
        let mut units = Vec::new();
        for (i, ch) in template_str.chars().enumerate() {
            if let Ok(unit) = BarcodeUnit::try_from(ch) {
                units.push(unit);
            } else {
                return Err(i)
            }
        }
        Ok(BarcodeTemplate { units })
    }
}


fn rpad(s: &str, size: usize, c: char) -> String {
    let to_fill = size.saturating_sub(s.len());
    format!("{}{}", s, c.to_string().repeat(to_fill))
}


fn calculate_minimal_instructions(barcode: &str) -> usize {
    for i in 1..(barcode.len()+1) {
        // For each size, we have to find a candidate pattern by looking at the
        // start of the barcode
        let mut candidate_template = BarcodeTemplate::try_from(&barcode[..i]).expect("Could not resolve token");
        let mut is_valid = true;
        let barcode_padded = rpad(barcode,barcode.len().div_ceil(i)*i, '?');
        // Then check if it could fit in all subsequent groups
        for pos in (i..barcode_padded.len()).step_by(i) {
            let patch = &barcode_padded[pos..(pos+i)];
            let patch_template = BarcodeTemplate::try_from(patch).expect("Found unknown char");
            if let Ok(merged_template) = candidate_template.merge(&patch_template) {
                candidate_template = merged_template;
            } else {
                is_valid = false;
                break
            }
        }

        if is_valid {
            debug!("Found template {candidate_template:?} of size {i} for barcode {barcode}");
            return i;
        }

    }

    panic!("Unreachable");
}

fn solve() -> String {
    let path = "Day 4/P1/input.txt";
    let data = fs::read_to_string(path).expect("Expected file");

    let mut sum = 0;
    for barcode in data.lines() {
        debug!("{barcode}");
        sum += calculate_minimal_instructions(barcode);
    }

    sum.to_string()
}

fn main() {
    env_logger::init();

    let answer = solve();
    println!("{answer}");
}
