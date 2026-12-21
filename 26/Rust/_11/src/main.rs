use std::fs;

#[derive(Clone, Copy)]
enum Operation {
    PlusEquals(isize),
    MinusInverted(isize),
}

#[derive(Clone, Copy)]
enum Condition {
    LessThan(isize),
    GreaterThan(isize),
}

#[derive(Clone, Copy)]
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
    let mut num_matches = 0;
    let mut slice_counter = 0;
    for i in (0..isize::MAX) {
        if i % 100_000 == 0 && i > 0 {
            println!(
                "Processed {} * 2 indexes, found {} matches, which is {} from the slice",
                i, num_matches, slice_counter
            );
            slice_counter = 0;
        }
        let mut current = i;
        for instruction in instructions {
            current = instruction.execute(current);
        }
        if current == target {
            num_matches += 1;
            slice_counter += 1;
        }
        let mut current = -i;
        for instruction in instructions {
            current = instruction.execute(current);
        }
        if current == target {
            num_matches += 1;
            slice_counter += 1;
        }
    }
    num_matches
}

fn main() {
    let instructions = read_input("input.txt");
    println!("Part one: {}", part_one(2026, &instructions));
    println!("Part two: {}", part_two(2026, &instructions));
}
