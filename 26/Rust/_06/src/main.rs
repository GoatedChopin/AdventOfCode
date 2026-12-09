use std::collections::{HashMap, HashSet};
use std::fs;

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];
    fn move_coord(&self, coord: (usize, usize)) -> (usize, usize) {
        use Direction::*;
        match self {
            Up => (coord.0.saturating_sub(1), coord.1),
            Down => (coord.0 + 1, coord.1),
            Left => (coord.0, coord.1.saturating_sub(1)),
            Right => (coord.0, coord.1 + 1),
        }
    }
}

#[derive(Clone)]
struct Graph {
    inner: HashMap<usize, HashSet<usize>>,
}

impl Graph {
    fn prune(&mut self) -> usize {
        let keys: Vec<usize> = self.inner.keys().copied().collect();
        let Some(least_connections) = self.inner.iter().map(|(_, value)| value.len()).min() else {
            return 0;
        };
        let nodes_to_prune: Vec<usize> = self
            .inner
            .iter()
            .filter(|(_, value)| value.len() == least_connections)
            .map(|(key, _)| *key)
            .collect();

        for n in nodes_to_prune.iter() {
            self.inner.remove(n);
            for key in keys.iter() {
                if let Some(connections) = self.inner.get_mut(key) {
                    connections.remove(n);
                }
            }
        }

        nodes_to_prune.len()
    }

    fn center(&self) -> usize {
        let inner_clone = self.clone();
        let center = part_one(inner_clone);
        center
    }

    fn get_node(coord: (usize, usize), matrix: &Vec<Vec<Option<usize>>>) -> Option<usize> {
        *matrix
            .get(coord.0)?
            .get(coord.1)
            .map(|u| u)
            .unwrap_or(&None)
    }

    fn get_coord(node: usize, matrix: &Vec<Vec<Option<usize>>>) -> Option<(usize, usize)> {
        for (r, row) in matrix.iter().enumerate() {
            for (c, val) in row.iter().enumerate() {
                if let Some(v) = val {
                    if *v == node {
                        return Some((r, c));
                    }
                }
            }
        }
        None
    }

    fn adjacent_nodes(
        &self,
        coord: (usize, usize),
        matrix: &Vec<Vec<Option<usize>>>,
    ) -> Vec<usize> {
        let mut out = Vec::new();
        for neighbor in neighbors(coord) {
            let Some(current_node) = Graph::get_node(neighbor, matrix) else {
                continue;
            };
            out.push(current_node);
        }
        out
    }

    fn point_exists(coord: (usize, usize), matrix: &Vec<Vec<Option<usize>>>) -> bool {
        coord.0 < matrix.len() && coord.1 < matrix.get(0).unwrap_or(&Vec::new()).len()
    }

    fn render(matrix: &Vec<Vec<Option<usize>>>) {
        for row in matrix {
            println!(
                "{:?}",
                row.iter()
                    .map(|opt| match opt {
                        Some(v) => v.to_string(),
                        None => "-".to_string(),
                    })
                    .collect::<Vec<String>>()
            );
        }
    }

    fn violated(
        &self,
        coord: (usize, usize),
        node: usize,
        matrix: &Vec<Vec<Option<usize>>>,
    ) -> bool {
        let neighbor_values = self.adjacent_nodes(coord, matrix);
        if let Some(valid_neighbors) = self.inner.get(&node) {
            if neighbor_values.iter().any(|v| !valid_neighbors.contains(v)) {
                return true;
            }
        }
        false
    }

    fn fill_matrix(&self, matrix: &mut Vec<Vec<Option<usize>>>) {
        let size = matrix.len();
        let center = self.center();
        let center_coord = (size / 2, size / 2);
        // Graph::render(matrix);
        // println!();
        let mut visited = HashSet::new();
        matrix[center_coord.0][center_coord.1] = Some(center);
        visited.insert(center);
        if matrix.len() == 1 {
            return;
        }
        let Some(neighbor_values) = self.inner.get(&center) else {
            return;
        };
        let mut initial_order = Vec::new();
        for a in neighbor_values {
            if initial_order.is_empty() {
                initial_order.push(*a);
            }
            for b in neighbor_values {
                if *a == *b {
                    continue;
                }
                if initial_order.contains(a) && initial_order.contains(b) {
                    continue;
                }
                let shared_neighbors = self
                    .inner
                    .get(a)
                    .unwrap_or(&HashSet::new())
                    .intersection(self.inner.get(b).unwrap_or(&HashSet::new()))
                    .count();
                if shared_neighbors <= 1 {
                    continue;
                }
                // println!(
                //     "{} is adjacent to {} because they share {} neighbors",
                //     a, b, shared_neighbors
                // );
                if !initial_order.contains(a) {
                    initial_order.push(*a);
                }
                if !initial_order.contains(b) {
                    initial_order.push(*b);
                }
                break;
            }
        }
        for (coord, value) in Direction::ALL
            .into_iter()
            .map(|delta| delta.move_coord(center_coord))
            .zip(initial_order.into_iter())
        {
            matrix[coord.0][coord.1] = Some(value);
            visited.insert(value);
        }

        // Graph::render(matrix);
        let mut unproductive_rounds = 0;
        while let Some(to_fill) = self.points_to_fill(matrix) {
            let mut filled = 0;
            for coord in to_fill {
                if matrix[coord.0][coord.1].is_some() {
                    continue;
                }
                let Some(expected_value) = self.expected_value(coord, matrix, &visited) else {
                    continue;
                };
                matrix[coord.0][coord.1] = Some(expected_value);
                visited.insert(expected_value);
                filled += 1;
            }
            if filled == 0 {
                unproductive_rounds += 1;
            }
            if unproductive_rounds == 100 {
                println!("Stagnated at {} nodes", visited.len());
                Graph::render(matrix);
                let points_to_fill = self.points_to_fill(matrix);
                println!("Points to fill: {:?}", points_to_fill);
                for coord in points_to_fill.unwrap() {
                    println!(
                        "{:?} -> {:?}",
                        coord,
                        self.expected_value(coord, matrix, &visited)
                    );
                }
                println!("Valid neighbors for {} -> {:?}", 105, self.inner.get(&105));
                panic!();
            }
        }
    }

    fn expected_value(
        &self,
        coord: (usize, usize),
        matrix: &Vec<Vec<Option<usize>>>,
        visited: &HashSet<usize>,
    ) -> Option<usize> {
        let current_neighbor_nodes: HashSet<(usize, (usize, usize))> = neighbors(coord)
            .into_iter()
            .filter_map(|neighbor| {
                let Some(node) = Graph::get_node(neighbor, matrix) else {
                    return None;
                };
                Some((node, neighbor))
            })
            .collect();
        println!(
            "Node neighbors for {:?}: {:?}",
            coord, current_neighbor_nodes
        );
        if current_neighbor_nodes.len() < 2 {
            return None;
        }
        // If any of the neighbor nodes currently only have 1 option left, that's our node.
        if let Some(only_remaining_option) =
            current_neighbor_nodes
                .iter()
                .find_map(|(neighbor_node, neighbor_coord)| {
                    let Some(valid_neighbor_adjacencies) = self.inner.get(neighbor_node) else {
                        return None;
                    };
                    let current_neighbor_adjacencies: HashSet<usize> = neighbors(*neighbor_coord)
                        .into_iter()
                        .filter_map(|c| Graph::get_node(c, matrix))
                        .collect();
                    let remaining_options: Vec<usize> = valid_neighbor_adjacencies
                        .difference(&current_neighbor_adjacencies)
                        .map(|&u| u)
                        .collect();
                    if remaining_options.len() != 1 {
                        return None;
                    }
                    Some(remaining_options[0])
                })
        {
            return Some(only_remaining_option);
        }
        let Some(matching_node) = self.inner.iter().find_map(|(key, value)| {
            if *key == 105 {
                println!("DEBUG 105: {:?}", value);
            }
            if visited.contains(key) {
                println!("Can't visit neighbor {}, already visited", key);
                return None;
            }
            let bad_neighbors = current_neighbor_nodes.difference(value).count();
            if bad_neighbors == 0 {
                println!("Node {} perfectly matches", key);
                return Some(key);
            }
            return None;
        }) else {
            return None;
        };
        Some(*matching_node)
    }

    fn points_to_fill(&self, matrix: &mut Vec<Vec<Option<usize>>>) -> Option<Vec<(usize, usize)>> {
        let mut out = Vec::new();
        let mut visited = HashMap::new();
        let mut none_coords = HashSet::new();
        for (r, row) in matrix.iter().enumerate() {
            for (c, opt) in row.iter().enumerate() {
                if let Some(val) = opt {
                    visited.insert(*val, (r, c));
                } else {
                    none_coords.insert((r, c));
                }
            }
        }
        let visited_set: HashSet<usize> = visited.iter().map(|(k, _)| *k).collect();

        // Get all points that are None with at least 2 neighbors that are Some.
        for coord in none_coords.into_iter() {
            let neighbors = self.adjacent_nodes(coord, matrix);
            if neighbors.len() >= 2 {
                out.push(coord);
            }
        }

        // Get all points that are Some with only 1 unvisited neighbor.
        for (node, coord) in visited.into_iter() {
            if let Some(connections) = self.inner.get(&node) {
                let disjoint = connections.difference(&visited_set).count();
                if disjoint > 1 {
                    continue;
                }
                let adjacent_none_coordinates: Vec<(usize, usize)> = neighbors(coord)
                    .into_iter()
                    .filter(|c| Graph::point_exists(*c, matrix) && matrix[c.0][c.1].is_none())
                    .collect();
                if adjacent_none_coordinates.len() > 1 {
                    continue;
                }
                out.extend(adjacent_none_coordinates);
            }
        }

        match out.len() == 0 {
            true => None,
            false => Some(out),
        }
    }

    fn matrix(&self) -> Vec<Vec<Option<usize>>> {
        let size = self.inner.len().isqrt();
        let mut out = Vec::new();
        out.extend((0..size).map(|_| Vec::from_iter((0..size).map(|_| None))));

        self.fill_matrix(&mut out);

        out
    }

    fn rotate(matrix: &Vec<Vec<Option<usize>>>) -> Vec<Vec<Option<usize>>> {
        let mut new_matrix = matrix.clone();
        let size = matrix.len();
        for (r, row) in matrix.iter().enumerate() {
            for (c, val) in row.iter().enumerate() {
                new_matrix[c][size - r - 1] = *val;
            }
        }
        new_matrix
    }

    fn flip(matrix: &Vec<Vec<Option<usize>>>) -> Vec<Vec<Option<usize>>> {
        let mut new_matrix = matrix.clone();
        for (r, row) in matrix.iter().enumerate() {
            new_matrix[matrix.len() - r - 1] = row.clone();
        }
        new_matrix
    }
}

fn neighbors(coord: (usize, usize)) -> Vec<(usize, usize)> {
    [
        (coord.0.saturating_sub(1), coord.1),
        (coord.0 + 1, coord.1),
        (coord.0, coord.1.saturating_sub(1)),
        (coord.0, coord.1 + 1),
    ]
    .into_iter()
    .filter(|c| coord != *c)
    .collect()
}

fn read_input(path: &str) -> Graph {
    let s = fs::read_to_string(path).expect("Input file must exist");
    let mut inner: HashMap<usize, HashSet<usize>> = HashMap::new();
    s.lines().into_iter().for_each(|line| {
        let Some((left, right)) = line.split_once("-") else {
            return;
        };
        let Ok(left_u) = left.parse() else {
            return;
        };
        let right_elements: Vec<usize> = right
            .split(",")
            .into_iter()
            .map(|el| {
                let u: usize = el.parse().expect("Bad connection input");
                u
            })
            .collect();
        if let Some(connections) = inner.get_mut(&left_u) {
            connections.extend(right_elements.iter());
        } else {
            inner.insert(
                left_u,
                HashSet::from_iter(right_elements.iter().map(|u| *u)),
            );
        }
        for el in right_elements {
            if let Some(connections) = inner.get_mut(&el) {
                connections.insert(left_u);
            } else {
                inner.insert(el, HashSet::from([left_u]));
            }
        }
    });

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
    let mut graph = graph;
    while graph.inner.len() > 1 {
        graph.prune();
    }
    let Some((node, _)) = graph.inner.iter().find(|_| true) else {
        return 0;
    };
    return *node;
}

fn part_two(
    graph: Graph,
    orientations: Vec<(usize, (usize, usize))>,
    target: usize,
) -> (usize, usize) {
    let mut matrix = graph.matrix();

    for _ in 0..4 {
        if !orientations.iter().all(|(node, coord)| {
            if let Some(current_value) = Graph::get_node(*coord, &matrix) {
                if current_value == *node {
                    return true;
                }
            }
            return false;
        }) {
            matrix = Graph::rotate(&matrix);
        } else {
            break;
        }
    }

    if !orientations.iter().all(|(node, coord)| {
        if let Some(current_value) = Graph::get_node(*coord, &matrix) {
            if current_value == *node {
                return true;
            }
        }
        return false;
    }) {
        matrix = Graph::flip(&matrix);
    }

    for _ in 0..4 {
        if !orientations.iter().all(|(node, coord)| {
            if let Some(current_value) = Graph::get_node(*coord, &matrix) {
                if current_value == *node {
                    return true;
                }
            }
            return false;
        }) {
            matrix = Graph::rotate(&matrix);
        } else {
            break;
        }
    }

    if orientations.iter().any(|(node, coord)| {
        if let Some(current_value) = Graph::get_node(*coord, &matrix) {
            if current_value != *node {
                return true; // Not oriented correctly
            }
        }
        return false;
    }) {
        panic!("Could not satisfy orientations");
    }

    if let Some(coord) = Graph::get_coord(target, &matrix) {
        return coord;
    }
    panic!("Could not find node");
}

fn main() {
    let graph = read_input("input.txt");
    let center = part_one(graph.clone());
    println!("Part one: {}", center);
    println!(
        "Part two: {:?}",
        part_two(
            graph,
            vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
            2026
        )
    );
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
    }

    #[test]
    fn test_part_two() {
        // passes
        let graph = read_input("test.txt");
        let matrix = graph.matrix();
        assert_eq!(matrix.len(), 3);
        let coord = part_two(graph, vec![(2, (0, 2))], 3);
        assert_eq!(coord, (2, 0));
    }
}
