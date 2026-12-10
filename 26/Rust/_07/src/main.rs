use std::collections::HashMap;
use std::fs;
use std::ops::{Add, Div};

#[derive(Clone, Copy, Debug)]
struct Coord {
    x: isize,
    y: isize,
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

#[derive(Clone)]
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

#[derive(Clone)]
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

fn part_one(constraints: HashMap<String, Constraint>) -> Coord {
    resolve("SHOVEL", &constraints).expect("No solution found for part one")
}

fn part_two(constraints: HashMap<String, Constraint>) -> String {
    let coordinates: HashMap<String, Coord> = constraints
        .iter()
        .filter_map(|(name, _)| match resolve(name, &constraints) {
            Some(coord) => Some((name.clone(), coord)),
            None => None,
        })
        .collect();

    let Some((midpoint_x, _, _)) = coordinates
        .iter()
        .map(|(name, coord)| {
            let mut lesser_x: isize = 0;
            let mut greater_x: isize = 0;
            for (other_name, other_coord) in coordinates.iter() {
                if name == other_name {
                    continue;
                }
                if other_coord.x < coord.x {
                    lesser_x += 1;
                } else if other_coord.x > coord.x {
                    greater_x += 1;
                }
            }
            (name, lesser_x, greater_x)
        })
        .min_by(|(_, alx, agx), (_, blx, bgx)| alx.abs_diff(*agx).cmp(&blx.abs_diff(*bgx)))
    else {
        panic!("No points to compare")
    };

    let Some((midpoint_y, _, _)) = coordinates
        .iter()
        .map(|(name, coord)| {
            let mut lesser_y: isize = 0;
            let mut greater_y: isize = 0;
            for (other_name, other_coord) in coordinates.iter() {
                if name == other_name {
                    continue;
                }
                if other_coord.y < coord.y {
                    lesser_y += 1;
                } else if other_coord.y > coord.y {
                    greater_y += 1;
                }
            }
            (name, lesser_y, greater_y)
        })
        .min_by(|(_, aly, agy), (_, bly, bgy)| (aly.abs_diff(*agy)).cmp(&bly.abs_diff(*bgy)))
    else {
        panic!("No points to compare")
    };

    if midpoint_x == midpoint_y {
        return midpoint_x.clone();
    }
    println!("{} or {}", midpoint_x, midpoint_y);
    return "Uh Oh".to_string();
}

fn main() {
    let constraints = read_input("input.txt");
    println!("Part one: {:?}", part_one(constraints.clone()));
    println!("Part two: {:?}", part_two(constraints));
}
