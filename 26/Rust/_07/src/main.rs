use std::collections::HashMap;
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

fn read_input(path: &str) -> HashMap<String, Constraint> {
    let s = fs::read_to_string(path).expect("Input file must exist");
    s.trim()
        .lines()
        .map(|line| {
            let name = line
                .split_whitespace()
                .next()
                .expect("Location name must exist")
                .to_owned();
            let constraint = line.into();
            (name, constraint)
        })
        .collect()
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

fn search(
    target: &str,
    name: &str,
    constraints: &HashMap<String, Constraint>,
    path: Vec<(String, Constraint)>,
) -> Option<Vec<(String, Constraint)>> {
    use Constraint::*;
    // println!("Visiting {}, depth {}", name, path.len());
    if name == target {
        return Some(path);
    }
    let Some(constraint) = constraints.get(name) else {
        return None;
    };
    let out = Vec::from([(name.to_string(), constraint.clone())]);

    match constraint {
        Fixed(_) => None,
        Offset(from, offset) => match from {
            Location::Exact(_) => None,
            Location::Name(from_name) => search(target, from_name, constraints, out),
        },
        Split(left, right) => {
            let left_opt = match left {
                Location::Exact(_) => None,
                Location::Name(left_name) => search(target, left_name, constraints, out),
            };
            if left_opt.is_some() {
                return left_opt;
            }
            let right_opt = match right {
                Location::Exact(_) => None,
                Location::Name(right_name) => search(target, right_name, constraints, path),
            };
            if right_opt.is_some() {
                return right_opt;
            }
            None
        }
    }
}

fn lineage(name: &str, constraints: &HashMap<String, Constraint>) -> Vec<String> {
    use Constraint::*;
    println!("name: {}", name);
    let Some(constraint) = constraints.get(name) else {
        return vec![];
    };
    println!("Constraint: {:?}", constraint);
    let mut out = Vec::from([name.to_string()]);

    let descendants = match constraint {
        Fixed(_) => vec![],
        Offset(from, _) => match from {
            Location::Exact(_) => vec![],
            Location::Name(from_name) => lineage(from_name, constraints),
        },
        Split(left, right) => {
            let mut left_descendants = match left {
                Location::Exact(_) => {
                    vec![]
                }
                Location::Name(left_name) => lineage(left_name, constraints),
            };
            let right_descendants = match right {
                Location::Exact(_) => vec![],
                Location::Name(right_name) => lineage(right_name, constraints),
            };
            left_descendants.extend(right_descendants);
            left_descendants
        }
    };
    out.extend(descendants);
    return out;
}

fn part_one(constraints: HashMap<String, Constraint>) -> Coord {
    resolve("SHOVEL", &constraints).expect("No solution found for part one")
}

fn part_two(constraints: HashMap<String, Constraint>) -> Coord {
    let coordinates: HashMap<String, Coord> = constraints
        .iter()
        .filter_map(|(name, _)| match resolve(name, &constraints) {
            Some(coord) => Some((name.clone(), coord)),
            None => None,
        })
        .collect();

    for location in constraints.keys() {
        let Some(path) = search("X", location, &constraints, vec![]) else {
            continue;
        };
        println!("{:?}", path);
    }

    let Some(x_coord) = resolve("X", &constraints) else {
        panic!()
    };
    x_coord
}

fn main() {
    let constraints = read_input("input.txt");
    println!("Part one: {:?}", part_one(constraints.clone()));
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
