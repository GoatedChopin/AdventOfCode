use std::collections::HashSet;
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
            Operation::PlusEquals(val) => acc + val,
            Operation::MinusInverted(val) => val - acc,
        }
    }

    fn reverse(&self, target: isize) -> Vec<isize> {
        // 50 = x + 2 if x < 49
        // x = 48 (if we undo the operation, does the previous value satisfy the condition)
        // x = 50 (condition does not hold for the target value, so skipping it would work)
        let Some(condition) = self.condition else {
            return match self.operation {
                Operation::PlusEquals(val) => Vec::from([target - val]),
                Operation::MinusInverted(val) => Vec::from([val - target]),
            };
        };
        let mut matching_values = Vec::with_capacity(2);
        let conditional_value = match self.operation {
            Operation::PlusEquals(val) => target - val,
            Operation::MinusInverted(val) => val - target,
        };

        let condition_holds = |x: isize| match condition {
            Condition::GreaterThan(val) => x > val,
            Condition::LessThan(val) => x < val,
        };

        if !condition_holds(target) {
            matching_values.push(target);
        }

        if condition_holds(conditional_value) {
            matching_values.push(conditional_value);
        }

        return matching_values;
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
    let mut matching_values = HashSet::from([target]);
    let num_instructions = instructions.len();
    for (i, instruction) in instructions.iter().rev().enumerate() {
        let new_values = matching_values
            .into_iter()
            .flat_map(|v| instruction.reverse(v));
        matching_values = HashSet::from_iter(new_values);
        println!(
            "Matching values: {}, instructions remaining: {}",
            matching_values.len(),
            num_instructions - i - 1
        );
    }
    matching_values.len()
}

fn main() {
    let instructions = read_input("input.txt");
    println!("Part one: {}", part_one(2026, &instructions));
    println!("Part two: {}", part_two(2026, &instructions));
}
