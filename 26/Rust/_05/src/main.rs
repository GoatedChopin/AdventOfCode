use std::collections::HashSet;
use std::fs;

#[derive(Clone, Copy)]
enum Instruction {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl TryFrom<&str> for Instruction {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let scrubbed = value.replace("[", "").replace("]", "");
        if let Ok(u) = scrubbed.parse() {
            return Ok(Instruction::Append(u));
        }
        if scrubbed.starts_with("b") {
            return Ok(Instruction::Backspace);
        }
        if scrubbed.starts_with("o") {
            return Ok(Instruction::Octal);
        }
        if scrubbed.starts_with("/") {
            let scrubbed = scrubbed.replace("/", "");
            let Ok(u) = scrubbed.parse() else {
                return Err("Bad divide instruction integer");
            };
            return Ok(Instruction::Divide(u));
        }
        if scrubbed.starts_with("*") {
            let scrubbed = scrubbed.replace("*", "");
            let Ok(u) = scrubbed.parse() else {
                return Err("Bad multiply instruction integer");
            };
            return Ok(Instruction::Multiply(u));
        }
        if scrubbed.contains("->") {
            let Some((left, right)) = scrubbed.split_once("->") else {
                return Err("Bad replace syntax");
            };
            let Ok(left_u) = left.parse() else {
                return Err("Bad replace instruction integer");
            };
            let Ok(right_u) = right.parse() else {
                return Err("Bad replace instruction integer");
            };
            return Ok(Instruction::Replace(left_u, right_u));
        }

        Err("Bad instruction string")
    }
}

#[derive(Clone)]
struct Microwave {
    register: usize,
    bound: usize,
    instruction_set: Vec<Instruction>,
}

impl Microwave {
    fn to_string(&self) -> String {
        self.register.to_string()
    }

    fn execute(&mut self, instruction: Instruction) -> usize {
        use Instruction::*;
        match instruction {
            Append(u) => {
                if self.register == 0 {
                    self.register = u;
                    return self.register;
                }
                let s = self.to_string() + &u.to_string();
                let Ok(new_register) = s.parse() else {
                    return self.register;
                };
                self.register = new_register;
                return self.register;
            }
            Multiply(u) => {
                if self.register == 0 {
                    return self.register;
                }
                self.register *= u;
                return self.register;
            }
            Divide(u) => {
                if self.register == 0 {
                    return self.register;
                } else if u == 0 {
                    return self.register;
                }
                self.register /= u;
                return self.register;
            }
            Replace(a, b) => {
                let s = self.to_string().replace(&a.to_string(), &b.to_string());
                let Ok(new_register) = s.parse() else {
                    return self.register;
                };
                self.register = new_register;
                return self.register;
            }
            Octal => {
                let octal = to_octal(self.register);
                self.register = octal;
                return self.register;
            }
            Backspace => {
                let s = self.to_string();
                let Some(trimmed) = s.get(0..s.len() - 1) else {
                    return self.register;
                };
                let Ok(new_register) = trimmed.parse() else {
                    return self.register;
                };
                self.register = new_register;
                return self.register;
            }
        }
    }

    fn execute_bounded(&mut self, instruction: Instruction) -> usize {
        let current_state = self.register;
        let new_state = self.execute(instruction);
        if new_state > self.bound {
            self.register = current_state;
        }
        self.register
    }
}

fn exponentiate(base: usize, power: usize) -> usize {
    if power == 0 {
        return 1;
    }
    let mut out = 1;
    for _ in 0..power {
        out *= base;
    }
    out
}

fn to_octal(u: usize) -> usize {
    // 125 -> 175
    let mut power = 0;
    let base: usize = 8;
    while exponentiate(base, power) < u {
        power += 1;
    }
    power = power.saturating_sub(1);

    let mut v = Vec::new();
    let mut remainder = u;
    while remainder > 0 {
        let current_base = exponentiate(base, power);
        let digit = remainder / current_base;
        v.push(digit);
        remainder -= current_base * digit;
        power = power.saturating_sub(1);
    }

    let octal = v
        .into_iter()
        .rev()
        .enumerate()
        .map(|(i, d)| d * exponentiate(10, i))
        .sum();

    octal
}

fn read_input(path: &str) -> Microwave {
    let s = fs::read_to_string(path).expect("Input file must exist");
    let instruction_set = s
        .split_whitespace()
        .into_iter()
        .map(|chunk| Instruction::try_from(chunk).expect("Bad instruction value in input"))
        .collect();
    Microwave {
        register: 0,
        bound: 9999,
        instruction_set,
    }
}

fn part_one(microwave: Microwave) -> usize {
    let mut microwave = microwave;
    let instructions = microwave.instruction_set.clone();
    let mut visited = HashSet::new();
    let mut queue = Vec::from([(0, 0)]);
    while !queue.is_empty() {
        let Some((current_steps, current_val)) = queue.pop() else {
            continue;
        };
        if current_steps == 3 {
            visited.insert(current_val);
            continue;
        }
        for instruction in instructions.iter() {
            microwave.register = current_val;
            let new_val = microwave.execute(*instruction);
            queue.push((current_steps + 1, new_val));
        }
    }
    visited.into_iter().sum()
}

fn part_two(microwave: Microwave) -> usize {
    let mut microwave = microwave;
    let instructions = microwave.instruction_set.clone();
    let mut visited = HashSet::new();
    let mut queue = Vec::from([(0, 0)]);
    while !queue.is_empty() {
        let Some((current_steps, current_val)) = queue.pop() else {
            continue;
        };
        if current_steps == 10_000 {
            continue;
        }
        for instruction in instructions.iter() {
            microwave.register = current_val;
            let new_val = microwave.execute_bounded(*instruction);
            if visited.contains(&new_val) {
                continue;
            }
            visited.insert(new_val);
            queue.push((current_steps + 1, new_val));
        }
    }
    visited.into_iter().sum()
}

fn main() {
    let microwave = read_input("input.txt");
    println!("Part one: {}", part_one(microwave.clone()));
    println!("Part two: {}", part_two(microwave));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_instructions() {
        let instructions: Vec<Instruction> = Vec::new();
        let mut microwave = Microwave {
            register: 0,
            bound: 9999,
            instruction_set: instructions,
        };
        let append = Instruction::Append(1);
        assert_eq!(microwave.execute(append), 1);
        assert_eq!(microwave.execute(append), 11);
        let multiply = Instruction::Multiply(10);
        assert_eq!(microwave.execute(multiply), 110);
        let divide = Instruction::Divide(5);
        assert_eq!(microwave.execute(divide), 22);
        let divide = Instruction::Divide(5);
        assert_eq!(microwave.execute(divide), 4);
        let replace = Instruction::Replace(4, 100);
        assert_eq!(microwave.execute(replace), 100);
        let replace = Instruction::Replace(0, 3);
        assert_eq!(microwave.execute(replace), 133);
        let backspace = Instruction::Backspace;
        assert_eq!(microwave.execute(backspace), 13);
    }

    #[test]
    fn test_octal() {
        let instructions: Vec<Instruction> = Vec::new();
        let mut microwave = Microwave {
            register: 123,
            bound: 9999,
            instruction_set: instructions,
        };
        let octal = Instruction::Octal;
        assert_eq!(microwave.execute(octal), 173);
        assert_eq!(microwave.execute(octal), 255);
        microwave.register = 9;
        assert_eq!(microwave.execute(octal), 11);
        microwave.register = 7;
        assert_eq!(microwave.execute(octal), 7);
        microwave.register = 0;
        assert_eq!(microwave.execute(octal), 0);
    }
}
