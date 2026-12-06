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

    fn slices(&self, size: usize) -> Vec<Vec<char>> {
        let chars: Vec<char> = self.inner.chars().collect();
        let mut i = 0;
        let mut windows = Vec::new();
        while i < chars.len() {
            let Some(window) = chars.get(i..i + size) else {
                break;
            };
            windows.push(window.into());
            i += size;
        }
        let Some(remainder) = chars.get(i..) else {
            return windows;
        };
        windows.push(remainder.into());
        windows
    }

    fn is_repeat(&self, pattern: &str) -> Option<String> {
        let mut wildcards: HashMap<usize, char> = pattern
            .chars()
            .enumerate()
            .filter_map(|(i, c)| if c == '?' { Some((i, '?')) } else { None })
            .collect();
        println!("pattern: {}", pattern);
        for slice in self.slices(pattern.len()) {
            println!("slice: {:?}", slice);
            for (pchar, (char_index, schar)) in pattern.chars().zip(slice.into_iter().enumerate()) {
                if pchar == '?' {
                    let Some(wildcard_char) = wildcards.get(&char_index) else {
                        return None;
                    };
                    if *wildcard_char == '?' {
                        wildcards.insert(char_index, schar);
                        continue;
                    } else if schar != '?' && *wildcard_char != schar {
                        return None;
                    }
                }
                if schar == '?' {
                    continue;
                }
                if pchar != schar {
                    return None;
                }
            }
        }
        let true_pattern = pattern
            .chars()
            .enumerate()
            .map(|(i, c)| {
                if c == '?' {
                    return *wildcards.get(&i).unwrap_or(&'?');
                }
                return c;
            })
            .collect();
        return Some(true_pattern);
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
            let mut out: String = chars.into_iter().take(1).collect();
            if out.len() == 0 {
                out += &"a";
            }
            return out;
        }
        for i in 1..=self.inner.len() {
            // let Some(slice) = self.inner.get(0..i) else {
            //     return self.inner.clone();
            // };
            let slice = "?".repeat(i);
            if let Some(pattern) = self.is_repeat(&slice) {
                return pattern;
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
    let solutions: Vec<String> = barcodes
        .iter()
        .map(|barcode| barcode.minimum_instructions())
        .collect();
    barcodes
        .iter()
        .zip(solutions.iter())
        .for_each(|(code, pattern)| println!("{:?}\n{:?}\n\n", code.inner, pattern));
    solutions.iter().map(|s| s.len()).sum()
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
        assert!(barcode.is_repeat("abc").is_some());
        assert!(barcode.is_repeat("abcd").is_none());
        assert!(barcode.is_repeat("abca").is_none());
    }

    #[test]
    fn test_slices() {
        let barcode = Barcode::new("r?o".to_string());
        let slices = barcode.slices(2);
        assert_eq!(slices, vec![vec!['r', '?'], vec!['o']]);
        let barcode = Barcode::new("rgbrgbrgbr".to_string());
        let slices = barcode.slices(3);
        assert_eq!(
            slices,
            vec![
                vec!['r', 'g', 'b'],
                vec!['r', 'g', 'b'],
                vec!['r', 'g', 'b'],
                vec!['r']
            ]
        );
    }

    #[test]
    fn test_part_one() {
        let barcode = Barcode::new("rgbrgbrgbr".to_string());
        assert_eq!(barcode.minimum_instructions(), "rgb".to_string());
        let barcode = Barcode::new("?rv".to_string());
        assert_eq!(barcode.minimum_instructions(), "vr".to_string());
        let barcode = Barcode::new("o??v???y".to_string());
        assert_eq!(barcode.minimum_instructions(), "o?yv?".to_string());
        let barcode = Barcode::new("??bg?v??".to_string());
        assert_eq!(barcode.minimum_instructions(), "?vbg".to_string());
        let barcode = Barcode::new("??b?????".to_string());
        assert_eq!(barcode.minimum_instructions(), "b".to_string());
        let barcode = Barcode::new("???".to_string());
        assert_eq!(barcode.minimum_instructions(), "a".to_string());
        let barcode = Barcode::new("r?o".to_string());
        assert_eq!(barcode.minimum_instructions(), "r?o".to_string());
        let barcode = Barcode::new("g????yy?".to_string());
        assert_eq!(barcode.minimum_instructions(), "gyy?".to_string());
    }
}
