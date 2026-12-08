use std::collections::{HashMap, HashSet};
use std::fs;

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

    fn walk(
        &self,
        coord: (usize, usize),
        node: usize,
        matrix: &mut Vec<Vec<Option<usize>>>,
        visited: &mut HashSet<usize>,
    ) -> bool {
        matrix[coord.0][coord.1] = Some(node);
        visited.insert(node);
        if visited.len() == matrix.len() * matrix.len() {
            return true;
        }
        if self.violated(coord, node, matrix) {
            matrix[coord.0][coord.1] = None;
            visited.remove(&node);
            return false;
        }
        let neighbor_coords: Vec<(usize, usize)> = neighbors(coord)
            .into_iter()
            .filter(|n| Graph::point_exists(*n, matrix))
            .filter(|(row, col)| matrix[*row][*col].is_none())
            .collect();
        for neighbor in neighbor_coords {
            if let Some(connections) = self.inner.get(&node) {
                for neighbor_value in connections.iter() {
                    if visited.contains(neighbor_value) {
                        continue;
                    }
                    if self.walk(neighbor, *neighbor_value, matrix, visited) {
                        return true;
                    }
                }
            }
        }
        matrix[coord.0][coord.1] = None;
        visited.remove(&node);
        false
    }

    fn fill_matrix(&self, matrix: &mut Vec<Vec<Option<usize>>>) {
        let Some((corner_node, _)) = self.inner.iter().find(|(_, value)| value.len() == 2) else {
            return;
        };

        self.walk((0, 0), *corner_node, matrix, &mut HashSet::new());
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
    while matrix.iter().any(|row| row.iter().any(|v| v.is_none())) {
        matrix = graph.matrix();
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
