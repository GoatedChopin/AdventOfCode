use std::fs;

#[derive(Clone, Copy, Debug)]
enum Operation {
    PlusEquals(isize),
    MinusInverted(isize),
}

#[derive(Clone, Copy, Debug)]
enum Condition {
    LessThan(isize),
    GreaterThan(isize),
}

#[derive(Clone, Copy, Debug)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn execute(&self, acc: isize) -> isize {
        if let Some(condition) = self.condition {
            match condition {
                Condition::GreaterThan(val) => {
                    if acc <= val {
                        return acc;
                    }
                }
                Condition::LessThan(val) => {
                    if acc >= val {
                        return acc;
                    }
                }
            }
        }

        match self.operation {
            Operation::PlusEquals(val) => acc.saturating_add(val),
            Operation::MinusInverted(val) => val.saturating_sub(acc),
        }
    }

    fn ranges(&self, low: isize, high: isize, count: usize) -> Vec<(isize, isize, usize)> {
        let original = (low, high, count);
        let move_range = |a: isize, b: isize| {
            let (x, y) = (self.execute(a), self.execute(b));
            (x.min(y), x.max(y), count)
        };
        let Some(condition) = self.condition else {
            return vec![move_range(low, high)];
        };

        let mut out = Vec::new();
        match condition {
            Condition::GreaterThan(val) => {
                if high <= val {
                    return vec![original];
                }
                if low > val {
                    return vec![move_range(low, high)];
                }
                out.push((low, val, count));
                out.push(move_range(val + 1, high));
            }
            Condition::LessThan(val) => {
                if low >= val {
                    return Vec::from([original]);
                }
                if high < val {
                    return vec![move_range(low, high)];
                }
                out.push(move_range(low, val - 1));
                out.push((val, high, count));
            }
        }

        out
    }
}

impl TryFrom<&str> for Instruction {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts: Vec<&str> = value.split_whitespace().collect();
        let operation = match (parts[2] == "acc", parts[4] == "acc") {
            (true, _) => {
                // plus equal
                let Ok(val) = parts[4].parse() else {
                    return Err("Bad int on plus equal operation");
                };
                Operation::PlusEquals(val)
            }
            (_, true) => {
                let Ok(val) = parts[2].parse() else {
                    return Err("Bad int on minus inversion operation");
                };
                Operation::MinusInverted(val)
            }
            (_, _) => return Err("Bad input line"),
        };

        let condition = match parts.len() > 5 {
            true => {
                let comparator = parts[7];
                let Ok(val) = parts[8].parse() else {
                    return Err("Bad condition value");
                };
                match comparator {
                    ">" => Some(Condition::GreaterThan(val)),
                    "<" => Some(Condition::LessThan(val)),
                    _ => return Err("Bad comparator value"),
                }
            }
            false => None,
        };

        Ok(Instruction {
            operation,
            condition,
        })
    }
}

fn merge_ranges(ranges: Vec<(isize, isize, usize)>) -> Vec<(isize, isize, usize)> {
    let mut cuts: Vec<isize> = ranges
        .iter()
        .flat_map(|(low, high, _)| [*low, high.saturating_add(1)])
        .collect();

    // (0, 5, c1) and (3, 8, c2) and (8, 10, c3)
    // 0, 6, 3, 9, 8, 11
    // sort
    // 0, 3, 6, 8, 9, 11
    // (0, 2, c1), (3, 5, c1 + c2), (6, 7, c2), (8, 8, c2 + c3), (9, 10, c3)

    cuts.sort_unstable();
    cuts.dedup();

    let mut out = Vec::new();
    for w in cuts.windows(2) {
        let (start, end) = (w[0], w[1].saturating_sub(1));
        let count = ranges
            .iter()
            .filter(|(low, high, _)| *low <= start && *high >= end)
            .map(|(_, _, count)| count)
            .sum();
        if count > 0 {
            out.push((start, end, count));
        }
    }
    out
}

fn read_input(path: &str) -> Vec<Instruction> {
    let s = fs::read_to_string(path).expect("Input file must exist");
    s.trim()
        .lines()
        .map(|line| line.try_into().expect("Bad input line"))
        .collect()
}

fn part_one(index: isize, instructions: &[Instruction]) -> isize {
    let mut initial_value = index;
    for instruction in instructions {
        initial_value = instruction.execute(initial_value);
    }
    initial_value
}

fn part_two(target: isize, instructions: &[Instruction]) -> usize {
    let mut ranges = Vec::from([(-(1 << 60), 1 << 60, 1)]);

    for instruction in instructions {
        let new_ranges = ranges
            .into_iter()
            .flat_map(|r| instruction.ranges(r.0, r.1, r.2));
        ranges = Vec::from_iter(new_ranges);
        ranges = merge_ranges(ranges);
    }

    let matching_range = ranges
        .iter()
        .find(|(low, high, _)| *low <= target && *high >= target)
        .expect("No matching range");
    matching_range.2
}

fn main() {
    let instructions = read_input("input.txt");
    println!("Part one: {}", part_one(2026, &instructions));
    println!("Part two: {}", part_two(2026, &instructions));
}
