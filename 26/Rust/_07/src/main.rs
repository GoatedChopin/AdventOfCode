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

    /// For each unknown column, the row its pivot landed in (None = not pinned down).
    fn gaussian_elimination(&mut self, unknowns: usize) -> Vec<Option<usize>> {
        let rows = self.inner.len();
        let cols = self.inner[0].len();
        let mut pivot_row_of = vec![None; unknowns];
        let mut next = 0; // next row to place a pivot in
        for col in 0..unknowns {
            if next == rows {
                break;
            }
            let best = (next..rows)
                .max_by(|&a, &b| {
                    self.inner[a][col]
                        .abs()
                        .total_cmp(&self.inner[b][col].abs())
                })
                .unwrap();
            if self.inner[best][col].abs() < 1e-9 {
                continue; // nothing left pins this unknown down; move on
            }
            self.inner.swap(next, best);
            let p = self.inner[next][col];
            for v in 0..cols {
                self.inner[next][v] /= p;
            }
            for r in 0..rows {
                if r == next {
                    continue;
                }
                let factor = self.inner[r][col];
                for v in 0..cols {
                    self.inner[r][v] -= factor * self.inner[next][v];
                }
            }
            pivot_row_of[col] = Some(next);
            next += 1;
        }
        pivot_row_of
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
    let mut location_indexes: HashMap<&String, usize> = HashMap::new();
    let mut location_index = 0;

    let mut all_members = HashSet::new();
    for (name, _, members) in &inputs.members {
        all_members.insert(name);
        all_members.extend(members);
    }

    for member in all_members.iter() {
        location_indexes.insert(member, location_index);
        location_index += 1;
    }

    let x = location_index;
    let y = location_index + 1;
    let mut inner = Vec::new();
    for (name, constraint, _) in &inputs.members {
        let mut row = vec![0.0; location_index + 2];
        let me = location_indexes[name];
        match constraint {
            Constraint::Fixed(p) => {
                row[me] += 1.0;
                row[x] = p.x as f64;
                row[y] = p.y as f64;
            }
            Constraint::Offset(Location::Name(from), d) => {
                row[me] += 1.0;
                row[location_indexes[from]] -= 1.0;
                row[x] = d.x as f64;
                row[y] = d.y as f64;
            }
            Constraint::Split(Location::Name(a), Location::Name(b)) => {
                row[me] += 2.0;
                row[location_indexes[a]] -= 1.0;
                row[location_indexes[b]] -= 1.0;
            }
            _ => panic!("All constraints must match one of the above patterns"),
        }
        inner.push(row);
    }
    let mut matrix = Matrix { inner };
    let solution = matrix.gaussian_elimination(location_indexes.len());
    let Some(x_final_index) = solution[location_indexes[&"X".to_string()]] else {
        panic!("No solution for X found");
    };
    println!(
        "X row: {:?}",
        matrix.inner[x_final_index]
            .iter()
            .filter(|e| e.abs() > 0.00001)
            .collect::<Vec<&f64>>()
    );
    println!(
        "X is at {},{}",
        matrix.inner[x_final_index][x], matrix.inner[x_final_index][y],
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
        let _ = matrix.gaussian_elimination(0);
        // assert!(our_solution.is_ok());
        assert_eq!(matrix.inner, solution);
    }
}
