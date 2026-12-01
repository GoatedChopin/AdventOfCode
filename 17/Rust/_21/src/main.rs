use std::{
    fs,
    io::{Error, ErrorKind},
};

#[derive(Clone)]
struct Canvas {
    size: usize,
    inner: Vec<Vec<usize>>,
}

impl Canvas {
    fn sum(&self) -> usize {
        self.inner.iter().map(|v| v.iter().sum::<usize>()).sum()
    }

    fn matches(&self, coord: (usize, usize), rule: &Rule) -> bool {
        let mut rotated_rule = rule.clone();
        for _ in 0..4 {
            if self.raw_matches(coord, &rotated_rule) {
                return true;
            }
            rotated_rule = rule.rotate(1);
        }
        return false;
    }

    fn raw_matches(&self, coord: (usize, usize), rule: &Rule) -> bool {
        for row in 0..rule.input_size {
            for col in 0..rule.input_size {
                let current = self.inner[row + coord.0][col + coord.1];
                let from_rule = rule.input[row][col];
                if current != from_rule {
                    return false;
                }
            }
        }
        return true;
    }

    fn apply_rule(&mut self, rule: &Rule) {
        let mut matches = Vec::new();
        for row in 0..self.size - rule.input_size {
            for col in 0..self.size - rule.input_size {
                if self.matches((row, col), rule) {
                    matches.push(((row, col), rule));
                }
            }
        }
        let total_gain = matches
            .iter()
            .map(|(_, r)| r.output_size - r.input_size)
            .sum::<usize>();
        let mut new_inner = Vec::from_iter(
            (0..self.size + total_gain)
                .into_iter()
                .map(|_| Vec::from_iter((0..self.size + total_gain).into_iter().map(|_| 0))),
        );
        for (coord, rule) in matches {
            rule.apply(&mut new_inner, coord);
        }
        self.inner = new_inner;
        self.size = self.inner.len();
    }
}

impl TryFrom<&str> for Canvas {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let input_raw: Vec<&str> = value.lines().collect();

        let inner: Vec<Vec<usize>> = input_raw
            .into_iter()
            .map(|line| line.chars().map(|c| if c == '.' { 0 } else { 1 }).collect())
            .collect();

        let Some(Some(&size)) = inner.iter().map(|v| v.iter().max()).max() else {
            return Err("Empty rule");
        };

        Ok(Self { size, inner })
    }
}

#[derive(Clone)]
struct Rule {
    input_size: usize,
    output_size: usize,
    input: Vec<Vec<usize>>,
    output: Vec<Vec<usize>>,
}

impl Rule {
    fn apply(&self, v: &mut Vec<Vec<usize>>, coord: (usize, usize)) {
        for row in 0..self.output_size {
            for col in 0..self.output_size {
                v[row + coord.0][col + coord.1] = self.output[row][col];
            }
        }
    }

    fn rotate(&self, quarters: usize) -> Self {
        match quarters % 4 {
            0 => self.clone(),
            1 => {
                let mut new_input = self.input.clone();
                for row in 0..self.input_size {
                    for col in 0..self.input_size {
                        let new_row = self.input_size - col - 1;
                        let new_col = self.input_size - row - 1;
                        new_input[new_row][new_col] = self.input[row][col];
                    }
                }
                Self {
                    input_size: self.input_size,
                    output_size: self.output_size,
                    input: new_input,
                    output: self.output.clone(),
                }
            }
            2 => self.rotate(1).rotate(1),
            3 => self.rotate(1).rotate(1).rotate(1),
            _ => self.rotate(quarters % 4),
        }
    }
}

impl TryFrom<&str> for Rule {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let Some((input_raw, output_raw)) = value.split_once(" => ") else {
            return Err("No ' => ' found");
        };

        let input: Vec<Vec<usize>> = input_raw
            .split("/")
            .map(|line| line.chars().map(|c| if c == '.' { 0 } else { 1 }).collect())
            .collect();

        let output: Vec<Vec<usize>> = output_raw
            .split("/")
            .map(|line| line.chars().map(|c| if c == '.' { 0 } else { 1 }).collect())
            .collect();

        let input_size = input.len();

        let output_size = output.len();

        Ok(Self {
            input_size,
            output_size,
            input,
            output,
        })
    }
}

fn read_input(path: &str) -> Result<Vec<Rule>, Error> {
    let s = fs::read_to_string(path)?;
    let lines = s.trim().lines();
    let mut out = Vec::new();
    for line in lines {
        let Ok(rule) = Rule::try_from(line) else {
            return Err(Error::new(ErrorKind::InvalidData, "Bad rule input"));
        };
        out.push(rule);
    }
    Ok(out)
}

fn part_one(canvas: Canvas, rules: &[Rule]) -> usize {
    let mut canvas = canvas;
    for _ in 0..5 {
        for rule in rules {
            println!("{}", canvas.size % rule.input_size);
            if canvas.size % rule.input_size != 0 {
                continue;
            }
            for row in canvas.inner.iter() {
                println!("{:?}", row);
            }
            println!();
            canvas.apply_rule(rule);
        }
    }
    canvas.sum()
}

fn main() {
    let input = Canvas::try_from(".#.\n..#\n###").expect("Canvas must parse");
    let rules = read_input("input.txt").expect("Input file must exist");
    println!("Part one: {}", part_one(input, &rules));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_rule_matching() {
        let canvas = Canvas::try_from(".#.\n..#\n###").expect("Canvas must parse");
        let rule = Rule::try_from(".#/.. => ##./#../...").expect("Rule must parse");
        assert!(canvas.matches((0, 0), &rule));
    }
}
