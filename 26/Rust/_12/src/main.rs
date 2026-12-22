use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs;

#[derive(Clone, Copy)]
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
}

struct Range {
    lower_bound: Coordinate,
    upper_bound: Coordinate,
}

impl Range {
    fn includes(&self, coordinate: Coordinate) -> bool {
        self.lower_bound.row <= coordinate.row
            && self.lower_bound.col <= coordinate.col
            && self.upper_bound.row >= coordinate.row
            && self.upper_bound.col >= coordinate.col
    }
}

#[derive(Clone)]
struct Room {
    identifier: char,
    mundane: Vec<Vec<char>>,
    recursive: Vec<Vec<char>>,
}

struct Cache {
    range: Range,
    room: Room,
}

impl Cache {
    fn get(&self, coordinate: Coordinate) -> Option<char> {
        if !self.range.includes(coordinate) {
            return None;
        }
        let bounded = Coordinate::new(
            coordinate.row % self.room.mundane.len(),
            coordinate.col % self.room.mundane.len(),
        );
        Some(self.room.mundane[bounded.row][bounded.col])
    }

    fn set(&mut self, coordinate: Coordinate, room: Room) {
        let size = self.room.mundane.len();
        let mut upper_bound = Coordinate::new(0, 0);
        while upper_bound.row < coordinate.row {
            upper_bound.row *= size;
        }
        while upper_bound.col < coordinate.col {
            upper_bound.col *= size;
        }
        let lower_bound = Coordinate::new(upper_bound.row - size, upper_bound.col - size);
        let range = Range {
            lower_bound,
            upper_bound,
        };
        self.range = range;
        self.room = room;
    }
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            range: Range {
                lower_bound: Coordinate::new(1, 1),
                upper_bound: Coordinate { row: 0, col: 0 },
            },
            room: Room {
                identifier: '?',
                mundane: Vec::new(),
                recursive: Vec::new(),
            },
        }
    }
}

struct Schematic {
    rooms: HashMap<char, Room>,
    cache: Cache,
    size: usize,
    depth: usize,
}

impl Schematic {
    fn recursive_coordinate(&self, expanded_coordinate: Coordinate) -> Coordinate {
        let mut original_coordinate = expanded_coordinate;
        for _ in 0..self.depth {
            original_coordinate = Coordinate::new(
                original_coordinate.row / self.size,
                original_coordinate.col / self.size,
            );
        }
        original_coordinate
    }

    fn expand_coordinate(&self, coordinate: Coordinate) -> Coordinate {
        Coordinate::new(coordinate.row * self.size, coordinate.col * self.size)
    }

    fn get_room(&self, coordinate: Coordinate) -> &Room {
        let mut room = &self.rooms[&'T'];
        for level in (1..=self.depth).rev() {
            let scale = self.size.pow(level as u32);
            let row = coordinate.row / scale % self.size;
            let col = coordinate.col / scale % self.size;
            room = &self.rooms[&room.recursive[row][col]];
        }
        room
    }

    fn is_wall(&mut self, coordinate: Coordinate) -> bool {
        if let Some(c) = self.cache.get(coordinate) {
            return c == '#';
        }
        let room = self.get_room(coordinate);
        // self.cache.set(coordinate, room.clone());
        let bounded = Coordinate::new(coordinate.row % self.size, coordinate.col % self.size);
        room.mundane[bounded.row][bounded.col] == '#'
    }

    fn shortest_path(&mut self) -> usize {
        let num_columns = self.size.pow(self.depth as u32);
        let mut priority_queue = BinaryHeap::new();
        let mut start = Coordinate::new(0, 0);
        while priority_queue.len() < 1000 * self.depth {
            if !self.is_wall(start) {
                priority_queue.push((Reverse(num_columns), Reverse(0), start));
            }
            start = Coordinate::new(start.row + 1, start.col);
        }

        let mut visited = HashSet::new();
        while let Some((_, Reverse(steps), coord)) = priority_queue.pop() {
            if !visited.insert(coord) {
                continue;
            }
            visited.insert(coord);
            if visited.len() % 10_000 == 0 {
                println!("Visited {} nodes", visited.len());
            }
            if coord.col == num_columns - 1 {
                return steps;
            }
            for neighbor in Direction::ALL.iter().map(|d| coord.move_by(*d)) {
                if self.is_wall(neighbor) {
                    continue;
                }
                let new_cost = num_columns - neighbor.col + steps + 1;
                priority_queue.push((Reverse(new_cost), Reverse(steps + 1), neighbor));
            }
        }

        0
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
    let mut schematic = Schematic {
        rooms: rooms.clone(),
        cache: Cache::default(),
        size: rooms.get(&'T').unwrap().mundane.len(),
        depth,
    };
    schematic.shortest_path()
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
        assert_eq!(part_one(2, &rooms), 40);
    }
}
