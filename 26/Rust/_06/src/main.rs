use std::collections::{HashMap, HashSet};
use std::fs;

struct Graph {
    inner: HashMap<usize, HashSet<usize>>,
}

fn read_input(path: &str) -> Graph {
    let s = fs::read_to_string(path).expect("Input file must exist");
    let mut inner: HashMap<usize, HashSet<usize>> = s
        .lines()
        .into_iter()
        .filter_map(|line| {
            let Some((left, right)) = line.split_once("-") else {
                return None;
            };
            let Ok(left_u) = left.parse() else {
                return None;
            };
            let right_elements = right
                .split(",")
                .into_iter()
                .map(|el| el.parse().expect("Bad connection input"))
                .collect();
            Some((left_u, right_elements))
        })
        .collect();

    for (key, value) in inner.clone().iter() {
        for element in value {
            if let Some(connections) = inner.get_mut(element) {
                connections.insert(*key);
            }
        }
    }

    Graph { inner }
}

fn part_one(graph: Graph) -> usize {
    for (node, _) in graph.inner.iter() {
        let mut max_distance = 0;
        let mut max_distance_count = 0;
        let mut queue = Vec::from([(*node, 0)]);
        let mut visited: HashSet<usize> = HashSet::new();
        while !queue.is_empty() {
            let Some((current_node, current_steps)) = queue.pop() else {
                continue;
            };
            if current_steps > max_distance {
                max_distance = current_steps;
                max_distance_count = 0;
            } else if current_steps == max_distance {
                max_distance_count += 1;
            }
            if let Some(connections) = graph.inner.get(&current_node) {
                queue.extend(
                    connections
                        .iter()
                        .filter(|c| !visited.contains(c))
                        .map(|c| (*c, current_steps + 1)),
                );
                visited.extend(connections.iter());
            }
        }
        if max_distance_count == 4 {
            return *node;
        }
    }
    return 0;
}

fn main() {
    let graph = read_input("input.txt");
    println!("Part one: {}", part_one(graph));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        // passes
        let graph = read_input("test.txt");
        println!("{:?}", graph.inner);
        assert_eq!(part_one(graph), 6);
        assert!(false);
    }
}
