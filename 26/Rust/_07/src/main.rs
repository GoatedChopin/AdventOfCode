use itertools::Itertools;
use std::collections::HashMap;
use std::fs;
use std::ops::{Add, Div, Sub};

use plotters::prelude::*;

const OUT_FILE_NAME: &'static str = "chart.png";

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

    let mut slopes = HashMap::new();
    let mut slope_coords = HashMap::new();
    for combo in coordinates.iter().combinations(2) {
        let (_, left_coord) = combo[0];
        let (_, right_coord) = combo[1];
        let xlower = if left_coord.x < right_coord.x {
            left_coord
        } else {
            right_coord
        };
        if left_coord.y == right_coord.y || left_coord.x == right_coord.x {
            continue;
        }
        let xhigher = if left_coord.x < right_coord.x {
            right_coord
        } else {
            left_coord
        };
        let slope = *xhigher - *xlower;
        if let Some(count) = slopes.get_mut(&slope) {
            *count += 1;
        } else {
            slopes.insert(slope, 1);
            slope_coords.insert(slope, xlower);
        }
    }

    let mut ordered_slopes = slopes
        .into_iter()
        .sorted_by(|(aslope, acount), (bslope, bcount)| bcount.cmp(acount));
    let (most_common_slope, _) = ordered_slopes.next().expect("Must be two slopes");
    let (second_most_common_slope, _) = ordered_slopes.next().expect("Must be two slopes");

    let most_common_coord = slope_coords
        .get(&most_common_slope)
        .expect("Must be two slopes");
    let second_most_common_coord = slope_coords
        .get(&second_most_common_slope)
        .expect("Must be two slopes");

    println!(
        "Most common slope {:?}, Most common point {:?}\n Other slope {:?}, Other point {:?}",
        most_common_slope, most_common_coord, second_most_common_slope, second_most_common_coord
    );

    // let coord_diff = (**most_common_coord - **second_most_common_coord);
    // let intercept_x = (coord.diff.)
    //     / (second_most_common_slope.slope() - most_common_slope.slope());
    // let intercept_y = intercept_x * most_common_slope - most_common_coord;

    // y = ((y_delta/x_delta) * x - (point_on_line)
    // y = ((y_delta/x_delta) * x - (point_on_line)
    // ((y_delta/x_delta) * x - (point_on_line) = ((y_delta/x_delta) * x - (point_on_line)

    let min_x = coordinates
        .iter()
        .min_by(|(_, a), (_, b)| a.x.cmp(&b.x))
        .expect("Coordinate must exist")
        .1
        .x;

    let min_y = coordinates
        .iter()
        .min_by(|(_, a), (_, b)| a.y.cmp(&b.y))
        .expect("Coordinate must exist")
        .1
        .y;

    let max_x = coordinates
        .iter()
        .max_by(|(_, a), (_, b)| a.x.cmp(&b.x))
        .expect("Coordinate must exist")
        .1
        .x;

    let max_y = coordinates
        .iter()
        .max_by(|(_, a), (_, b)| a.y.cmp(&b.y))
        .expect("Coordinate must exist")
        .1
        .y;

    let root = BitMapBackend::new(OUT_FILE_NAME, (max_x as u32, max_y as u32)).into_drawing_area();
    root.fill(&WHITE);
    // let areas = root.split_by_breakpoints([944], [80]);
    let mut scatter_ctx = ChartBuilder::on(&root)
        .x_label_area_size(40)
        .y_label_area_size(40)
        .build_cartesian_2d(min_x..max_x, min_y..max_y)
        .expect("Chart must build");

    scatter_ctx
        .draw_series(
            coordinates
                .iter()
                .map(|(name, coord)| Circle::new((coord.x, coord.y), 2, GREEN.filled())),
        )
        .expect("Unable to draw series");

    root.present().expect("Unable to write to chart file");

    return "Uh Oh".to_string();
}

fn main() {
    let constraints = read_input("input.txt");
    println!("Part one: {:?}", part_one(constraints.clone()));
    println!("Part two: {:?}", part_two(constraints));
}
