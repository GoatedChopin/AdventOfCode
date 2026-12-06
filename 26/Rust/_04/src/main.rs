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

    fn minimum_instructions(&self) -> usize {
        for n in 1..self.inner.len() {
            let mut is_solved = true;
            let mut instructions = Vec::from_iter((0..n).map(|_| None));
            for (i, c) in self.inner.chars().enumerate() {
                if c == '?' {
                    continue;
                }
                let instruction_index = i % instructions.len();
                match instructions[instruction_index] {
                    Some(existing_char) => {
                        if c != existing_char {
                            is_solved = false;
                            break;
                        }
                    }
                    None => {
                        instructions[instruction_index] = Some(c);
                    }
                }
            }
            if is_solved {
                return n;
            }
        }
        return self.inner.len();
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
        .map(|barcode| barcode.minimum_instructions())
        .sum()
}

fn main() {
    let barcodes = read_input("input.txt");
    println!("Part one: {}", part_one(&barcodes));
    let long_barcode =
        barcodes
            .iter()
            .map(|barcode| barcode.inner.clone())
            .fold(String::new(), |mut acc, s| {
                acc += s.trim();
                acc
            });
    println!(
        "Part two: {}",
        part_one(&Vec::from([Barcode::new(long_barcode)]))
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let barcode = Barcode::new("rgbrgbrgbr".to_string());
        assert_eq!(barcode.minimum_instructions(), 3);
        let barcode = Barcode::new("?rv".to_string());
        assert_eq!(barcode.minimum_instructions(), 2);
        let barcode = Barcode::new("o??v???y".to_string());
        assert_eq!(barcode.minimum_instructions(), 5);
        let barcode = Barcode::new("??bg?v??".to_string());
        assert_eq!(barcode.minimum_instructions(), 4);
        let barcode = Barcode::new("??b?????".to_string());
        assert_eq!(barcode.minimum_instructions(), 1);
        let barcode = Barcode::new("???".to_string());
        assert_eq!(barcode.minimum_instructions(), 1);
        let barcode = Barcode::new("r?o".to_string());
        assert_eq!(barcode.minimum_instructions(), 3);
        let barcode = Barcode::new(
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".to_string(),
        );
        assert_eq!(barcode.minimum_instructions(), 16);
    }
}
