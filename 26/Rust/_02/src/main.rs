use itertools::Permutations;
use std::{collections::HashMap, fs};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Color {
    //roygbv
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    const MAX: usize = 6;

    fn steps_to(&self, c: Color) -> usize {
        let self_u: usize = self.numeric();
        let mut other_u: usize = c.numeric();
        while other_u <= self_u {
            other_u += Color::MAX;
        }
        other_u - self_u
    }

    fn numeric(&self) -> usize {
        use Color::*;
        match self {
            Red => 0,
            Orange => 1,
            Yellow => 2,
            Green => 3,
            Blue => 4,
            Violet => 5,
        }
    }
}

impl From<char> for Color {
    fn from(c: char) -> Self {
        use Color::*;
        match c {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => panic!("Bad char input for Color"),
        }
    }
}

fn read_input(path: &str) -> Vec<Color> {
    let s = fs::read_to_string(path).expect("Input file must exist");
    s.trim().chars().map(|c| c.into()).collect()
}

fn part_one(instructions: &[Color]) -> usize {
    let mut steps = 0;
    let mut current_color = Color::Red;
    for c in instructions {
        let steps_to = current_color.steps_to(*c);
        steps += steps_to;
        current_color = *c;
    }
    steps
}

fn rearrange(counts: HashMap<Color, usize>) -> Vec<Color> {
    let mut counts = counts;
    let mut rearranged = Vec::new();
    let mut current_color = Color::Red;
    while !counts.is_empty() {
        let current_counts = counts.clone();
        let Some((best_color, best_color_count)) = current_counts
            .iter()
            .max_by(|(a, _), (b, _)| a.steps_to(current_color).cmp(&b.steps_to(current_color)))
        else {
            continue;
        };
        rearranged.extend((0..*best_color_count).map(|_| *best_color));
        current_color = *best_color;
        counts.remove(best_color);
    }
    rearranged
}

fn get_counts(instructions: &[Color]) -> HashMap<Color, usize> {
    instructions.iter().fold(HashMap::new(), |mut acc, c| {
        acc.insert(*c, acc.get(c).unwrap_or(&0) + 1);
        acc
    })
}

fn part_two(instructions: &[Color]) -> usize {
    let counts: HashMap<Color, usize> = get_counts(instructions);
    let rearranged = rearrange(counts);
    part_one(&rearranged)
}

fn main() {
    let instructions = read_input("input.txt");
    println!("Part one: {}", part_one(&instructions));
    println!("Part two: {}", part_two(&instructions));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let instructions: Vec<Color> = "obbvb".chars().map(|c| c.into()).collect();
        assert_eq!(part_one(&instructions), 16);
        let instructions: Vec<Color> = "roygbv".chars().map(|c| c.into()).collect();
        assert_eq!(part_one(&instructions), 11);
        let instructions: Vec<Color> = "vbgyor".chars().map(|c| c.into()).collect();
        assert_eq!(part_one(&instructions), 30);
        let instructions: Vec<Color> = "vvvvvv".chars().map(|c| c.into()).collect();
        assert_eq!(part_one(&instructions), 35);
    }

    #[test]
    fn test_part_two() {
        use Color::*;
        let instructions: Vec<Color> = "rybryb".chars().map(|c| c.into()).collect();
        let counts = get_counts(&instructions);
        let rearranged = rearrange(counts);
        assert_eq!(rearranged, vec![Red, Red, Yellow, Yellow, Blue, Blue]);

        let instructions: Vec<Color> = "vrvbvg".chars().map(|c| c.into()).collect();
        let optimized: Vec<Color> = "rvvvbg".chars().map(|c| c.into()).collect();
        let counts = get_counts(&instructions);
        let rearranged = rearrange(counts);
        assert_eq!(rearranged, optimized);

        let instructions: Vec<Color> = "groovyyoyo".chars().map(|c| c.into()).collect();
        assert_eq!(part_two(&instructions), 55);
    }
}
