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

    fn windows(&self) -> Vec<usize> {
        let mut steps = 1;
        let mut size = self.seed.len();
        let mut windows = Vec::from([self.seed.len()]);
        while size < self.start + self.length {
            size += steps;
            windows.push(windows[windows.len() - 1] + steps);
            steps += 1;
        }
        windows
    }

    fn character_for(&self, index: usize, windows: &Vec<usize>) -> char {
        if index < self.seed.len() {
            return self
                .seed
                .char_indices()
                .find(|(i, _)| *i == index)
                .map(|(_, c)| c)
                .expect("Char must exist");
        }

        let mut window_index = windows.len() - 1;
        while windows[window_index] > index {
            window_index -= 1;
        }

        let relative_index = (window_index + 1)
            .saturating_sub(index - windows[window_index])
            .saturating_sub(1);
        let previous_index = window_index + relative_index;

        self.character_for(previous_index, windows)
    }

    fn derive(&self) -> String {
        let windows = self.windows();
        (self.start..self.start + self.length)
            .map(|i| self.character_for(i, &windows))
            .collect()
    }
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
    generator.derive()
}

fn main() {
    let mut generator = read_input("input.txt");
    println!("Part one: {}", part_one(generator.clone()));
    generator.start += 100_000_000_000_000 - 1;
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
        generator.start += 100_000_000_000_000 - 1;
        let windows = generator.windows();

        let indexes: Vec<usize> = (0..71).collect();
        let full_password: String = indexes
            .iter()
            .map(|i| generator.character_for(*i, &windows))
            .collect();
        assert_eq!(
            full_password,
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc"
        );
        assert_eq!(part_two(generator), "edebcaac");
    }
}
