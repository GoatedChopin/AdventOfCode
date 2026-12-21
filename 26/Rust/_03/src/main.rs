use std::collections::HashSet;
use std::fs;

fn read_input(path: &str) -> Vec<(usize, usize)> {
    let s = fs::read_to_string(path).expect("Input file must exist");
    let mut out = Vec::new();
    for (row, line) in s.lines().enumerate() {
        for (col, c) in line.chars().enumerate() {
            if c == '#' {
                out.push((row, col));
            }
        }
    }
    out
}

fn part_one(v: Vec<(usize, usize)>) -> usize {
    let mut num_squares = 0;
    let mut v = v;
    v.sort();
    let h: HashSet<(usize, usize)> = v.clone().into_iter().collect();
    for (row, col) in v.iter() {
        for (_, other_col) in v.iter().filter(|coord| coord.0 == *row && coord.1 > *col) {
            let side_length = other_col - col;
            let bottom_row = row + side_length;
            if h.contains(&(bottom_row, *col)) && h.contains(&(bottom_row, *other_col)) {
                num_squares += 1;
            }
        }
    }
    num_squares
}

fn get_corresponding_points(top: (usize, usize), left: (usize, usize)) -> [(usize, usize); 2] {
    let delta_rows = left.0 - top.0;
    let delta_cols = top.1 - left.1;
    let right = (top.0 + delta_cols, top.1 + delta_rows);
    let bottom = (left.0 + delta_cols, left.1 + delta_rows);
    [right, bottom]
}

fn part_two(v: Vec<(usize, usize)>) -> usize {
    let mut num_squares = 0;
    let mut v = v;
    v.sort();
    let h: HashSet<(usize, usize)> = v.clone().into_iter().collect();
    for (row, col) in v.iter() {
        for (_, other_col) in v.iter().filter(|coord| coord.0 == *row && coord.1 > *col) {
            let side_length = other_col - col;
            let bottom_row = row + side_length;
            if h.contains(&(bottom_row, *col)) && h.contains(&(bottom_row, *other_col)) {
                num_squares += 1;
            }
        }
    }
    for (row, col) in v.iter() {
        for (other_row, other_col) in v.iter().filter(|coord| coord.0 > *row && coord.1 < *col) {
            let corresponding = get_corresponding_points((*row, *col), (*other_row, *other_col));
            if corresponding.into_iter().all(|coord| h.contains(&coord)) {
                num_squares += 1;
            }
        }
    }
    num_squares
}
fn main() {
    let input = read_input("input.txt");
    println!("Part one: {}", part_one(input.clone()));
    println!("Part two: {}", part_two(input));
}
