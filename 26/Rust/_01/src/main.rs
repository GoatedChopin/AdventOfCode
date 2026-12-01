use std::{collections::HashMap, fs, io::Error};

fn read_input(path: &str) -> Result<Vec<usize>, Error> {
    let s = fs::read_to_string(path)?;
    Ok(s.lines()
        .into_iter()
        .map(|line| line.parse().expect("Bad usize input"))
        .collect())
}

fn part_one(input: &[usize]) -> usize {
    let mut h = HashMap::new();
    for i in input {
        if let Some(existing_count) = h.get_mut(i) {
            *existing_count += 1;
        } else {
            h.insert(*i, 1);
        }
    }

    let mut sorted_elements: Vec<(usize, usize)> = h.into_iter().collect();
    sorted_elements.sort_by(|(_, acount), (_, bcount)| bcount.cmp(acount));

    sorted_elements
        .iter()
        .map(|(element, _)| element)
        .take(3)
        .fold(1, |acc, x| acc * x)
}

fn part_two(input: &[usize]) -> usize {
    let mut h = HashMap::new();
    for i in input {
        if let Some(existing_count) = h.get_mut(i) {
            *existing_count += 1;
        } else {
            h.insert(*i, 1);
        }
    }

    let mut sorted_elements: Vec<(usize, usize)> = h.into_iter().collect();
    sorted_elements.sort_by(|(_, acount), (_, bcount)| acount.cmp(bcount));

    sorted_elements
        .iter()
        .map(|(element, _)| element)
        .take(3)
        .fold(1, |acc, x| acc * x)
}

fn main() {
    let input = read_input("input.txt").expect("Input file must exist");
    println!("Part one: {}", part_one(&input));
    println!("Part two: {}", part_two(&input));
}
