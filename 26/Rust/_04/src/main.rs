use std::{
    collections::{HashMap, HashSet},
    fs,
};

struct Barcode {
    inner: String,
}

impl Barcode {
    fn new(inner: String) -> Self {
        Self { inner }
    }

    fn is_repeat(&self, pattern: &str) -> bool {
        let mut wildcards: HashMap<usize, char> = pattern
            .chars()
            .enumerate()
            .filter_map(|(i, c)| if c == '?' { Some((i, '?')) } else { None })
            .collect();
        for i in (0..self.inner.len()).step_by(pattern.len()) {
            let Some(slice) = self.inner.get(i..i + pattern.len()) else {
                continue;
            };
            for (pchar, (char_index, schar)) in pattern.chars().zip(slice.chars().enumerate()) {
                if pchar == '?' {
                    let Some(wildcard_char) = wildcards.get(&char_index) else {
                        return false;
                    };
                    if *wildcard_char == '?' {
                        wildcards.insert(char_index, schar);
                        continue;
                    } else if *wildcard_char != schar {
                        return false;
                    }
                }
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

    /*
     *
     * abc?efg
     * a?cabcadc
     */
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
        for i in 1..=self.inner.len() {
            let Some(slice) = self.inner.get(0..i) else {
                return self.inner.clone();
            };
            if self.is_repeat(slice) {
                return slice.to_string();
            }
        }
        return self.inner.clone();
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
    barcodes
        .iter()
        .map(|barcode| barcode.minimum_instructions().len())
        .sum()
}

fn main() {
    let barcodes = read_input("input.txt");
    println!("Part one: {}", part_one(&barcodes));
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
