use std::fs;

#[derive(Clone)]
struct PasswordGenerator {
    seed: String,
    start: usize,
    length: usize,
}

impl PasswordGenerator {
    fn generate(&self) -> String {
        let mut state = self.seed.clone();
        let mut step = 0;
        while state.len() < self.start + self.length {
            let range = step..step + step + 1;
            let Some(slice) = state.get(range) else {
                panic!();
            };
            state += &slice.chars().rev().collect::<String>();
            step += 1;
        }
        state
            .get(self.start - 1..self.start + self.length - 1)
            .expect("Password state insufficient length")
            .to_string()
    }

    fn find_repeat(&self) -> String {
        let mut sub_generator = self.clone();
        sub_generator.start = 1;
        sub_generator.length = 1_000_000;
        let total_state = sub_generator.generate();
        let mut minimum_repeat = None;
        for slice_length in 1..total_state.len() {
            if slice_length % 10000 == 0 {
                println!("Trying {}", slice_length);
            }
            let Some(slice) = total_state.get(0..slice_length) else {
                continue;
            };
            if is_repeat(&total_state, slice) {
                minimum_repeat = Some(slice);
                break;
            }
        }
        println!("{:?}", minimum_repeat);
        "".to_string()
        // Do some integer arithmetic iteratively using step ++ algorithm from before,
        // but instead of growing the string, we'll just pretend we grew the string using
        // wraparound integer math
    }
}

fn is_repeat(large: &str, small: &str) -> bool {
    let pattern_chars: Vec<char> = small.chars().collect();
    for (i, c) in large.char_indices() {
        if c != pattern_chars[i % pattern_chars.len()] {
            return false;
        }
    }
    return true;
}

fn read_input(path: &str) -> PasswordGenerator {
    let s = fs::read_to_string(path).expect("Input file must exist");
    let lines: Vec<&str> = s
        .trim()
        .lines()
        .map(|line| {
            line.split_once(": ")
                .and_then(|parts| Some(parts.1))
                .expect("Lines must include :")
        })
        .collect();
    let seed = lines[0].to_owned();
    let start = lines[1].parse().expect("No start detected");
    let length = lines[2].parse().expect("No length detected");
    PasswordGenerator {
        seed,
        start,
        length,
    }
}

fn part_one(generator: PasswordGenerator) -> String {
    let password = generator.generate();
    password
}

fn part_two(generator: PasswordGenerator) -> String {
    let password = generator.find_repeat();
    password
}

fn main() {
    let generator = read_input("input.txt");
    println!("Part one: {}", part_one(generator.clone()));
    // generator.start += 100_000_000_000_000;
    println!("Part two: {}", part_two(generator));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let generator = read_input("test.txt");
        let password = generator.generate();
        assert_eq!(password, "dceacbed");
    }

    #[test]
    fn test_part_two() {
        let mut generator = read_input("test.txt");
        for i in 1..100 {
            generator.start = i;
            let password = generator.generate();
            for (i, c) in password.char_indices() {
                print!(
                    "{}",
                    generator
                        .seed
                        .chars()
                        .enumerate()
                        .find(|(_, c)| password
                            .get(i..password.len())
                            .unwrap()
                            .starts_with(&c.to_string()))
                        .map(|(i, _)| i)
                        .unwrap()
                );
            }
            println!(
                "\tinput: {} output: {}",
                generator
                    .seed
                    .chars()
                    .enumerate()
                    .find(|(_, c)| password.starts_with(&c.to_string()))
                    .map(|(i, _)| i)
                    .unwrap(),
                i
            );
        }
        assert!(false);
    }
}
