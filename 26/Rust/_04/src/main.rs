use regex::Regex;
use std::{collections::HashSet, fs};

struct Barcode {
    inner: String,
}

impl Barcode {
    fn new(inner: String) -> Self {
        Self { inner }
    }

    fn is_repeat(&self, pattern: &str) -> bool {
        for i in (0..self.inner.len()).step_by(pattern.len()) {
            let Some(slice) = self.inner.get(i..i + pattern.len()) else {
                continue;
            };
            for (pchar, schar) in pattern.chars().zip(slice.chars()) {
                if schar == '?' {
                    continue;
                }
                if pchar != schar {
                    return false;
                }
            }
        }
        return true;
    }

    fn minimum_instructions(&self) -> String {
        let chars: HashSet<char> = self
            .inner
            .chars()
            .into_iter()
            .filter_map(|c| if c == '?' { None } else { Some(c) })
            .collect();
        if chars.len() <= 1 {
            return "a".to_string();
        }
        let mut wildcards = vec![];
        let mut instructions = "".to_owned();
        for (i, c) in self.inner.char_indices() {
            if self.is_repeat(&instructions) {
                return instructions;
            }
            if c == '?' {
                wildcards.push(i);
            }
            instructions += &c.to_string();
        }
        instructions
    }
}

fn read_input(path: &str) -> Vec<Barcode> {
    let s = fs::read_to_string(path).expect("Input file must exist");
    s.lines()
        .into_iter()
        .map(|line| Barcode::new(line.trim().chars().collect()))
        .collect()
}

fn part_one(barcodes: &Vec<Barcode>) -> usize {
    0
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_is_repeat() {
        let barcode = Barcode::new("abca?cabcab".to_string());
        assert!(barcode.is_repeat("abc"));
        assert!(!barcode.is_repeat("abcd"));
        assert!(!barcode.is_repeat("abca"));
    }
}
