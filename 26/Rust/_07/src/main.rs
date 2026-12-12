use std::collections::{HashMap, HashSet};
use std::fs;
use std::ops::{Add, Div, Sub};

struct Matrix {
    inner: Vec<Vec<f64>>,
}

impl Matrix {
    fn swap(&mut self, a: usize, b: usize) {
        self.inner.swap(a, b);
    }

    fn guassian_elimination(&mut self) -> Result<(), &str> {
        if self.inner.len() == 0 || self.inner[0].len() == 0 {
            return Err("Cannot perform guassian elimination on empty matrix");
        }

        for col in 0..self.inner.len() {
            let mut val = -f64::INFINITY;
            let mut swap_row = 0;
            for row in col..self.inner.len() {
                let element = self.inner[row][col];
                if val < element {
                    val = element;
                    swap_row = row;
                }
            }
            let target_row = col;
            self.swap(target_row, swap_row);
            let current_coefficient = self.inner[target_row][target_row];
            for var in 0..self.inner[0].len() {
                self.inner[target_row][var] = self.inner[target_row][var] / current_coefficient;
            }
            for row in 0..self.inner.len() {
                if row == target_row {
                    continue;
                }
                let other_coefficient = self.inner[row][col];
                let multiple = other_coefficient / current_coefficient;
                for var in 0..self.inner[0].len() {
                    let current_val = self.inner[target_row][var];
                    let other_val = self.inner[row][var];
                    let new_val = other_val - (current_val * multiple);
                    self.inner[row][var] = new_val;
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
struct Coord {
    x: isize,
    y: isize,
}

impl Coord {
    fn slope(&self) -> f64 {
        let fx = self.x as f64;
        let fy = self.y as f64;
        fy / fx
    }
}

impl Add for Coord {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Coord {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Div<isize> for Coord {
    type Output = Self;
    fn div(self, rhs: isize) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl From<&str> for Coord {
    fn from(value: &str) -> Self {
        let Some((left, right)) = value.split_once(",") else {
            panic!("Bad Coord input");
        };
        let Ok(left_val) = left.parse() else {
            panic!("Bad Left Coord input");
        };
        let Ok(right_val) = right.parse() else {
            panic!("Bad Right Coord input");
        };

        Self {
            x: left_val,
            y: right_val,
        }
    }
}

#[derive(Clone, Debug)]
enum Location {
    Exact(Coord),
    Name(String),
}

impl From<&str> for Location {
    fn from(value: &str) -> Self {
        if value.contains(",") {
            return Location::Exact(value.into());
        }
        Location::Name(value.to_string())
    }
}

#[derive(Clone, Debug)]
enum Constraint {
    Fixed(Coord),
    Offset(Location, Coord),
    Split(Location, Location),
}

impl Constraint {
    fn members(&self) -> Vec<String> {
        let mut members = Vec::new();
        match self {
            Constraint::Fixed(_) => {}
            Constraint::Offset(location, _) => match location {
                Location::Name(member) => members.push(member.clone()),
                _ => {}
            },
            Constraint::Split(a, b) => {
                match a {
                    Location::Name(member) => members.push(member.clone()),
                    _ => {}
                }
                match b {
                    Location::Name(member) => members.push(member.clone()),
                    _ => {}
                }
            }
        };
        members
    }

    fn fixed_position(&self) -> Option<Coord> {
        match self {
            Constraint::Fixed(position) => Some(*position),
            _ => None,
        }
    }
}

impl From<&str> for Constraint {
    fn from(value: &str) -> Self {
        let parts: Vec<&str> = value.split_whitespace().collect();
        match (parts[2], parts[3]) {
            ("at", _) => {
                // Exact
                let coord = parts[3].into();
                Constraint::Fixed(coord)
            }
            ("between", _) => {
                // Split
                let left = parts[3].into();
                let right = parts[5].into();
                Constraint::Split(left, right)
            }
            (_, "from") => {
                // Offset
                // FQSMNR is -220,-280 from SKJSMR
                let offset = parts[2].into();
                let from = parts[4].into();
                Constraint::Offset(from, offset)
            }
            (_, _) => panic!("Unexpected Constraint input"),
        }
    }
}

struct Inputs {
    constraint_map: HashMap<String, Constraint>,
    members: Vec<(String, Constraint, HashSet<String>)>,
}

fn read_input(path: &str) -> Inputs {
    let s = fs::read_to_string(path).expect("Input file must exist");
    let mut members = Vec::new();
    let mut constraint_map = HashMap::new();
    for line in s.trim().lines() {
        let name = line
            .split_whitespace()
            .next()
            .expect("Location name must exist")
            .to_owned();
        let constraint: Constraint = line.into();
        constraint_map.insert(name.clone(), constraint.clone());
        let constraint_members =
            HashSet::from_iter([name.clone()].into_iter().chain(constraint.members()));
        members.push((name, constraint, constraint_members));
    }

    Inputs {
        constraint_map,
        members,
    }
}

fn resolve(name: &str, constraints: &HashMap<String, Constraint>) -> Option<Coord> {
    use Constraint::*;
    let Some(constraint) = constraints.get(name) else {
        return None;
    };

    match constraint {
        Fixed(coord) => Some(*coord),
        Offset(from, offset) => Some(
            *offset
                + match from {
                    Location::Exact(from_coord) => *from_coord,
                    Location::Name(from_name) => resolve(from_name, constraints)?,
                },
        ),
        Split(left, right) => {
            let left_coord = match left {
                Location::Exact(coord) => *coord,
                Location::Name(left_name) => resolve(left_name, constraints)?,
            };
            let right_coord = match right {
                Location::Exact(coord) => *coord,
                Location::Name(right_name) => resolve(right_name, constraints)?,
            };
            Some((right_coord + left_coord) / 2)
        }
    }
}

fn part_one(constraints: HashMap<String, Constraint>) -> Coord {
    resolve("SHOVEL", &constraints).expect("No solution found for part one")
}

fn all_constraints_for(
    name: &str,
    members: &Vec<(String, Constraint, HashSet<String>)>,
) -> Vec<(String, Constraint, HashSet<String>, usize)> {
    let mut relevant = Vec::new();
    let mut found = 0;
    let mut visited = HashSet::new();
    let mut relevant_names = HashSet::from([name.to_owned()]);
    let mut iterations = 0;
    loop {
        for (i, (constraint_name, constraint, constraint_members)) in members.iter().enumerate() {
            if visited.contains(&i) {
                continue;
            }
            if constraint_members.intersection(&relevant_names).count() == 0 {
                continue;
            }

            relevant.push((
                constraint_name.clone(),
                constraint.clone(),
                constraint_members.clone(),
                iterations,
            ));
            relevant_names.extend(constraint_members.iter().map(|s| s.clone()));
            visited.insert(i);
            found += 1;
        }
        if found == 0 {
            break;
        }
        found = 0;
        iterations += 1;
    }
    relevant
}

fn resolve_simple_positions(inputs: &mut Inputs) {
    let mut should_continue = true;
    let mut iterations = 0;
    while should_continue && iterations < 1000 {
        should_continue = false;
        for (name, constraint, members) in inputs.members.iter() {
            if members.iter().all(|member| {
                if let Some(known_constraint) = inputs.constraint_map.get(member) {
                    if known_constraint.fixed_position().is_some() {
                        return true;
                    }
                    return false;
                }
                false
            }) {
                continue;
            }

            if let Some(position) = constraint.fixed_position() {
                inputs
                    .constraint_map
                    .insert(name.clone(), Constraint::Fixed(position));
                continue;
            }
            for member in members {
                if let Some(known_constraint) = inputs.constraint_map.get(member) {
                    if let Some(position) = known_constraint.fixed_position() {
                        inputs
                            .constraint_map
                            .insert(name.clone(), Constraint::Fixed(position));
                        continue;
                    }
                }
                if let Some(position) = resolve(member, &inputs.constraint_map) {
                    inputs
                        .constraint_map
                        .insert(member.clone(), Constraint::Fixed(position));
                    should_continue = true;
                }
            }
            let Some(position) = resolve(name, &inputs.constraint_map) else {
                continue;
            };
            inputs
                .constraint_map
                .insert(name.clone(), Constraint::Fixed(position));
            should_continue = true;
        }
        iterations += 1;
    }
}

fn part_two(inputs: Inputs) -> Coord {
    // let coordinates: HashMap<String, Coord> = constraints
    //     .iter()
    //     .filter_map(|(name, _)| match resolve(name, &constraints) {
    //         Some(coord) => Some((name.clone(), coord)),
    //         None => None,
    //     })
    //     .collect();
    // Find every constraint related to X
    let mut inputs = inputs;
    let mut relevant_constraints = all_constraints_for("X", &inputs.members);
    for item in relevant_constraints.iter() {
        println!("{} -> {:?}\t({})", item.0, item.1, item.3);
    }
    println!(
        "{} constraints in total, only {} are relevant to X",
        inputs.members.len(),
        relevant_constraints.len()
    );

    let initial_fixed_positions = relevant_constraints
        .iter()
        .map(|(_, c, _, _)| match c {
            Constraint::Fixed(_) => true,
            _ => false,
        })
        .count();
    println!(
        "{} constraints are simple at the start",
        inputs
            .constraint_map
            .values()
            .filter(|constraint| constraint.fixed_position().is_some())
            .count()
    );
    inputs.members = relevant_constraints
        .into_iter()
        .map(|r| (r.0, r.1, r.2))
        .collect();
    resolve_simple_positions(&mut inputs);
    println!(
        "{} positions are known after resolving",
        inputs
            .constraint_map
            .values()
            .filter(|constraint| constraint.fixed_position().is_some())
            .count()
    );
    Coord { x: 0, y: 0 }
}

fn main() {
    let constraints = read_input("input.txt");
    println!(
        "Part one: {:?}",
        part_one(constraints.constraint_map.clone())
    );
    println!("Part two: {:?}", part_two(constraints));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_guassian_elimination() {
        let mut matrix = Matrix {
            inner: vec![
                vec![1.0, 1.0, 2.0, 1.0],
                vec![0.0, 1.0, 1.0, 2.0],
                vec![0.0, 0.0, 1.0, 3.0],
            ],
        };
        let solution = vec![
            vec![1.0, 0.0, 0.0, -4.0],
            vec![0.0, 1.0, 0.0, -1.0],
            vec![0.0, 0.0, 1.0, 3.0],
        ];
        let our_solution = matrix.guassian_elimination();
        assert!(our_solution.is_ok());
        assert_eq!(matrix.inner, solution);
    }
}
