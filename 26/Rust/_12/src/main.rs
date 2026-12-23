use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;
use std::ops::Sub;

#[derive(Clone, Copy, Eq, PartialEq, Hash, Ord, PartialOrd)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Right,
        Direction::Left,
    ];

    fn opposite(&self) -> Direction {
        use Direction::*;
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}

#[derive(PartialEq, PartialOrd, Eq, Ord, Hash, Clone, Copy)]
struct Coordinate {
    row: usize,
    col: usize,
}

impl Coordinate {
    fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    fn move_by(&self, direction: Direction) -> Self {
        use Direction::*;
        match direction {
            Up => Coordinate::new(self.row.saturating_sub(1), self.col),
            Down => Coordinate::new(self.row + 1, self.col),
            Left => Coordinate::new(self.row, self.col.saturating_sub(1)),
            Right => Coordinate::new(self.row, self.col + 1),
        }
    }

    fn manhattan(&self) -> usize {
        self.row + self.col
    }
}

impl Sub for Coordinate {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(
            self.row.saturating_sub(rhs.row),
            self.col.saturating_sub(rhs.col),
        )
    }
}

#[derive(Clone)]
struct Room {
    identifier: char,
    mundane: Vec<Vec<char>>,
    recursive: Vec<Vec<char>>,
}

impl Room {
    fn get_mundane(&self, coordinate: Coordinate) -> char {
        self.mundane[coordinate.row][coordinate.col]
    }

    fn mundane_path(&self, from: Direction, to: Direction) -> Option<usize> {
        if from == to {
            return Some(0);
        }

        let size = self.mundane.len();

        let start = match from {
            Direction::Up => Coordinate::new(0, size / 2),
            Direction::Down => Coordinate::new(size - 1, size / 2),
            Direction::Left => Coordinate::new(size / 2, 0),
            Direction::Right => Coordinate::new(size / 2, size - 1),
        };

        let target = match to {
            Direction::Up => Coordinate::new(0, size / 2),
            Direction::Down => Coordinate::new(size - 1, size / 2),
            Direction::Left => Coordinate::new(size / 2, 0),
            Direction::Right => Coordinate::new(size / 2, size - 1),
        };

        let mut priority_queue = BinaryHeap::from([(Reverse(size), Reverse(0), start)]);
        let mut visited = HashSet::new();
        while let Some((_, Reverse(steps), coord)) = priority_queue.pop() {
            if !visited.insert(coord) {
                continue;
            }
            visited.insert(coord);
            if coord == target {
                return Some(steps);
            }
            for neighbor in Direction::ALL.iter().map(|d| coord.move_by(*d)) {
                if !self.in_bounds(neighbor) {
                    continue;
                }
                if self.get_mundane(neighbor) == '#' {
                    continue;
                }
                let new_cost = (target - neighbor).manhattan();
                priority_queue.push((Reverse(steps + new_cost + 1), Reverse(steps + 1), neighbor));
            }
        }

        None
    }

    fn in_bounds(&self, coordinate: Coordinate) -> bool {
        coordinate.row < self.mundane.len() && coordinate.col < self.mundane.len()
    }
}

struct Schematic {
    rooms: HashMap<char, Room>,
    cost: Vec<HashMap<(char, Direction, Direction), usize>>,
    size: usize,
    depth: usize,
}

impl Schematic {
    fn new(rooms: HashMap<char, Room>, depth: usize) -> Self {
        let size = rooms
            .iter()
            .next()
            .expect("Empty schematic not allowed")
            .1
            .mundane
            .len();

        let mut initial_cost = HashMap::new();

        rooms.iter().for_each(|(id, room)| {
            for from_dir in Direction::ALL {
                for to_dir in Direction::ALL {
                    if from_dir == to_dir {
                        continue;
                    }
                    let Some(cost) = room.mundane_path(from_dir, to_dir) else {
                        continue;
                    };
                    initial_cost.insert((*id, from_dir, to_dir), cost);
                }
            }
        });

        Self {
            size,
            depth,
            rooms,
            cost: Vec::from([initial_cost]),
        }
    }

    fn compute_costs(&mut self, depth: usize) {
        for i in 1..depth {
            let mut new_costs = HashMap::new();
            for (room_id, _) in self.rooms.iter() {
                for from in Direction::ALL {
                    for to in Direction::ALL {
                        let Some(cost) = self.shortest_path(*room_id, from, to, i) else {
                            continue;
                        };
                        new_costs.insert((*room_id, from, to), cost);
                    }
                }
            }
            self.cost.push(new_costs);
        }
    }

    fn shortest_path(
        &self,
        room_id: char,
        from: Direction,
        to: Direction,
        depth: usize,
    ) -> Option<usize> {
        if from == to {
            return Some(0);
        }
        if self.cost.len() < depth {
            panic!("Cost must be iteratively filled over time")
        }

        let size = self.size;

        let start = match from {
            Direction::Up => Coordinate::new(0, size / 2),
            Direction::Down => Coordinate::new(size - 1, size / 2),
            Direction::Left => Coordinate::new(size / 2, 0),
            Direction::Right => Coordinate::new(size / 2, size - 1),
        };

        let target = match to {
            Direction::Up => Coordinate::new(0, size / 2),
            Direction::Down => Coordinate::new(size - 1, size / 2),
            Direction::Left => Coordinate::new(size / 2, 0),
            Direction::Right => Coordinate::new(size / 2, size - 1),
        };

        let mut priority_queue =
            BinaryHeap::from([(Reverse(size), Reverse(0), from.opposite(), start)]);
        let mut visited = HashSet::new();
        while let Some((_, Reverse(steps), traveling_dir, coord)) = priority_queue.pop() {
            if !visited.insert((coord, traveling_dir)) {
                continue;
            }
            let tile = self.rooms[&room_id].recursive[coord.row][coord.col];
            if coord == target {
                if let Some(final_leg) =
                    self.get_cost(tile, traveling_dir.opposite(), to, depth - 1)
                {
                    return Some(steps + final_leg);
                }
            }
            for (dir, neighbor) in Direction::ALL.iter().map(|d| (*d, coord.move_by(*d))) {
                if !self.in_bounds(neighbor) {
                    continue;
                }
                if traveling_dir.opposite() == dir {
                    continue;
                }
                let Some(travel_cost) =
                    self.get_cost(tile, traveling_dir.opposite(), dir, depth - 1)
                else {
                    continue;
                };
                let new_cost = (target - neighbor).manhattan() + steps + travel_cost;
                priority_queue.push((
                    Reverse(new_cost),
                    Reverse(steps + travel_cost + 1),
                    dir,
                    neighbor,
                ));
            }
        }

        None
    }

    fn in_bounds(&self, coordinate: Coordinate) -> bool {
        coordinate.row < self.size && coordinate.col < self.size
    }

    fn get_cost(
        &self,
        room_id: char,
        from: Direction,
        to: Direction,
        depth: usize,
    ) -> Option<usize> {
        self.cost[depth].get(&(room_id, from, to)).map(|u| *u)
    }
}

fn read_input(path: &str) -> HashMap<char, Room> {
    let s = fs::read_to_string(path).expect("Input file must exist");
    let lines: Vec<&str> = s.trim().split("\n\n").collect();
    lines
        .as_chunks::<3>()
        .0
        .iter()
        .map(|[key_line, recursive_lines, mundane_lines]| {
            let identifier: char = key_line
                .trim()
                .replace("Room \"", "")
                .chars()
                .next()
                .expect("Bad room key");
            let recursive = recursive_lines
                .lines()
                .map(|line| line.chars().collect())
                .collect();
            let mundane = mundane_lines
                .lines()
                .map(|line| line.chars().collect())
                .collect();
            (
                identifier,
                Room {
                    identifier,
                    mundane,
                    recursive,
                },
            )
        })
        .collect()
}

fn part_one(depth: usize, rooms: &HashMap<char, Room>) -> usize {
    let mut schematic = Schematic::new(rooms.clone(), depth + 1);
    schematic.compute_costs(schematic.depth);
    schematic
        .shortest_path('T', Direction::Left, Direction::Right, schematic.depth)
        .expect("Must be an answer")
}

fn main() {
    let rooms = read_input("input.txt");
    println!("Part one: {}", part_one(8, &rooms));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let rooms = read_input("example.txt");
        assert_eq!(part_one(0, &rooms), 40);
        assert_eq!(part_one(8, &rooms), 19472200);
    }
}
