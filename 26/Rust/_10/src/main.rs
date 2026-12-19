use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs;
use std::ops::Add;

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash, Default, Debug)]
struct Coord {
    row: isize,
    col: isize,
}

impl Coord {
    fn new(row: isize, col: isize) -> Self {
        Self { row, col }
    }

    fn distance(&self, other: Coord) -> usize {
        self.row.abs_diff(other.row) + self.col.abs_diff(other.col)
    }
}

impl Add for Coord {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            row: self.row + rhs.row,
            col: self.col + rhs.col,
        }
    }
}

impl From<Direction> for Coord {
    fn from(value: Direction) -> Self {
        use Direction::*;
        match value {
            Up => Self::new(-1, 0),
            Down => Self::new(1, 0),
            Left => Self::new(0, -1),
            Right => Self::new(0, 1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd, Eq, Ord)]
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
        Direction::Left,
        Direction::Right,
    ];
}

impl From<Direction> for char {
    fn from(d: Direction) -> char {
        match d {
            Direction::Up => 'U',
            Direction::Down => 'D',
            Direction::Left => 'L',
            Direction::Right => 'R',
        }
    }
}

impl From<Coord> for Direction {
    fn from(value: Coord) -> Self {
        use Direction::*;
        match (value.row, value.col) {
            (-1, 0) => Up,
            (1, 0) => Down,
            (0, -1) => Left,
            (0, 1) => Right,
            _ => Up,
        }
    }
}

#[derive(Clone, Copy)]
enum Space {
    Empty,
    Wall,
    Shelter,
}

#[derive(Clone, Default, Debug)]
struct Robot {
    coord: Coord,
    instructions: Vec<Direction>,
}

impl Robot {
    fn new(coord: Coord) -> Self {
        Self {
            coord,
            ..Default::default()
        }
    }
}

#[derive(Clone)]
struct Region {
    grid: HashMap<Coord, Space>,
    robot_locations: HashMap<Coord, usize>,
    robots: Vec<Robot>,
}

impl Region {
    // Going to do a bfs flood fill to find every shelter a robot could theoretically get to, if ignoring collisions from other robots.
    fn pathfind_robots(&mut self) -> Result<HashMap<usize, HashSet<Coord>>, &'static str> {
        let mut queue: VecDeque<(usize, Coord, Vec<Direction>)> = self
            .robot_locations
            .iter()
            .map(|(coord, robot_id)| (*robot_id, *coord, Vec::new()))
            .collect();
        let mut visited: HashSet<(usize, Coord)> = HashSet::new();
        // Which shelters can each robot reach?
        let mut can_reach: HashMap<usize, HashSet<Coord>> = (0..self.robots.len())
            .map(|i| (i, HashSet::new()))
            .collect();

        // Gready search over the grid, find the closest shelter to each robot.
        // If robots are directly blocking each other's paths, for some reason, we may need to do some more complex pathfinding.
        while !queue.is_empty() {
            let Some((robot_id, current, directions)) = queue.pop_front() else {
                continue;
            };
            if !self.robots[robot_id].instructions.is_empty() {
                continue;
            }
            let Some(space) = self.grid.get(&current) else {
                continue;
            };
            match space {
                Space::Shelter => {
                    if self.robot_locations.contains_key(&current) {
                        continue;
                    }
                    self.robots[robot_id].instructions = directions;
                    if let Some(reachable) = can_reach.get_mut(&robot_id) {
                        reachable.insert(current);
                    } else {
                        can_reach.insert(robot_id, HashSet::from([current]));
                    }
                    continue;
                }
                Space::Wall => continue,
                _ => {}
            }
            for dir in Direction::ALL {
                let new_coord = current + dir.into();
                if visited.contains(&(robot_id, new_coord)) {
                    continue;
                }
                visited.insert((robot_id, new_coord));
                let mut new_directions = directions.clone();
                new_directions.push(dir);
                queue.push_back((robot_id, new_coord, new_directions));
            }
        }
        Ok(can_reach)
    }

    fn cost_grid(&self) -> HashMap<Coord, usize> {
        let shelters = self.grid.iter().filter_map(|(coord, space)| match space {
            Space::Shelter => Some((*coord, 0)),
            _ => None,
        });
        let mut queue: VecDeque<(Coord, usize)> = VecDeque::from_iter(shelters);
        let mut visited: HashMap<Coord, usize> = HashMap::new();
        while let Some((current, current_steps)) = queue.pop_front() {
            let Some(space) = self.grid.get(&current) else {
                continue;
            };
            match space {
                Space::Wall => continue,
                _ => {}
            }
            visited.insert(current, current_steps);

            for dir in Direction::ALL {
                let new_coord = current + dir.into();
                if visited.contains_key(&new_coord) {
                    continue;
                }
                queue.push_back((new_coord, current_steps + 1));
            }
        }

        visited
    }

    fn move_robot(&self, coord: Coord, dir: Direction) -> Coord {
        let desired_coord = coord + dir.into();
        match self.grid.get(&desired_coord) {
            Some(Space::Empty) => desired_coord,
            Some(Space::Shelter) => desired_coord,
            Some(Space::Wall) => coord,
            None => coord,
        }
    }

    fn execute_instructions(&self, instructions: &[Direction]) -> Vec<Coord> {
        let mut robots: Vec<Coord> = self.robots.iter().map(|r| r.coord).collect();
        for dir in instructions {
            for robot_coord in robots.iter_mut() {
                *robot_coord = self.move_robot(*robot_coord, *dir);
            }
        }
        robots
    }

    fn max_distance_from_shelters(
        robot_locations: &[Coord],
        cost_grid: &HashMap<Coord, usize>,
    ) -> usize {
        robot_locations
            .iter()
            .map(|coord| match cost_grid.get(coord) {
                Some(u) => *u,
                None => panic!("Traveled off the map"),
            })
            .max()
            .unwrap_or(0)
    }

    fn all_on_shelter(&self, robot_locations: &[Coord]) -> bool {
        robot_locations
            .iter()
            .all(|coord| match self.grid.get(coord) {
                Some(Space::Shelter) => true,
                _ => false,
            })
    }

    fn broadcast_robots(&mut self) -> Vec<Direction> {
        let snapshot: Vec<Coord> = self.robots.iter().map(|r| r.coord).collect();
        // let region_max_instructions = part_one(Vec::from([self.clone()]));
        let mut visited: HashSet<Vec<Coord>> = HashSet::new();
        let cost_grid = self.cost_grid();
        let initial_positions = self.robots.iter().map(|r| r.coord).collect::<Vec<Coord>>();
        let initial_cost = Region::max_distance_from_shelters(&initial_positions, &cost_grid);
        if initial_cost == 0 {
            return Vec::new();
        }
        let mut queue =
            BinaryHeap::from([(Reverse(initial_cost), Vec::new(), initial_positions, 0)]);

        while let Some((_, instructions, positions, steps)) = queue.pop() {
            if !visited.insert(positions.clone()) {
                continue;
            }
            for dir in Direction::ALL {
                for (i, c) in positions.iter().enumerate() {
                    self.robots[i].coord = *c;
                }
                let mut new_instructions = instructions.clone();
                new_instructions.push(dir);
                let new_coords = self.execute_instructions(&[dir]);
                if visited.contains(&new_coords) {
                    continue;
                }
                let new_cost =
                    Region::max_distance_from_shelters(&new_coords, &cost_grid) + steps + 1;
                if self.all_on_shelter(&new_coords) {
                    return new_instructions;
                }
                queue.push((
                    Reverse(new_cost),
                    new_instructions,
                    new_coords.clone(),
                    steps + 1,
                ));
            }
            for (i, c) in snapshot.iter().enumerate() {
                self.robots[i].coord = *c;
            }
        }

        panic!("No solution found")
    }
}

impl From<&str> for Region {
    fn from(value: &str) -> Self {
        let mut grid = HashMap::new();
        let mut robot_locations = HashMap::new();
        let mut robots = Vec::new();

        let lines = value.lines();
        for (r, line) in lines.enumerate() {
            for (c, ch) in line.chars().enumerate() {
                match ch {
                    '#' => {
                        grid.insert(Coord::new(r as isize, c as isize), Space::Wall);
                    }
                    '.' => {
                        grid.insert(Coord::new(r as isize, c as isize), Space::Empty);
                    }
                    'S' => {
                        grid.insert(Coord::new(r as isize, c as isize), Space::Shelter);
                    }
                    '@' => {
                        grid.insert(Coord::new(r as isize, c as isize), Space::Empty);
                        robot_locations.insert(Coord::new(r as isize, c as isize), robots.len());
                        robots.push(Robot::new(Coord::new(r as isize, c as isize)))
                    }
                    _ => {}
                };
            }
        }
        Self {
            grid,
            robot_locations,
            robots,
        }
    }
}

fn read_input(path: &str) -> Vec<Region> {
    let s = fs::read_to_string(path).expect("Input file must exist");
    let regions_raw = s.split_terminator("\n\n");
    regions_raw
        .map(|raw| {
            let region = Region::from(raw);
            region
        })
        .collect()
}

fn part_one(regions: Vec<Region>) -> usize {
    regions
        .into_iter()
        .map(|region| {
            let mut region = region;
            let _ = region.pathfind_robots();
            // region
            //     .robots
            //     .iter()
            //     .for_each(|r| println!("{:?}", r.instructions.len()));
            region
                .robots
                .iter()
                .map(|r| r.instructions.len())
                .sum::<usize>()
        })
        .product()
}

fn part_two(regions: Vec<Region>) -> usize {
    regions
        .into_iter()
        .map(|region| {
            let mut region = region;
            let instructions = region.broadcast_robots();
            println!(
                "{:?}",
                instructions
                    .iter()
                    .map(|&d| {
                        let c: char = d.into();
                        c
                    })
                    .collect::<String>()
            );
            return instructions.len();
        })
        .product()
}

fn main() {
    let regions = read_input("input.txt");
    println!("Part one: {}", part_one(regions.clone()));
    println!("Part two: {}", part_two(regions));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        let mut regions = read_input("test.txt");
        regions.iter_mut().for_each(|region| {
            let _ = region.pathfind_robots();
        });
        let instruction_counts: Vec<usize> = regions
            .iter()
            .map(|region| region.robots.iter().map(|r| r.instructions.len()).sum())
            .collect();
        assert_eq!(instruction_counts[0], 28);
        assert_eq!(instruction_counts[1], 36);
        assert_eq!(instruction_counts[2], 48);

        let regions = read_input("test.txt");
        assert_eq!(part_one(regions), 48384);
    }

    #[test]
    fn test_part_two() {
        let mut regions = read_input("test.txt");
        let paths: Vec<Vec<Direction>> = regions
            .iter_mut()
            .map(|region| region.broadcast_robots())
            .collect();
        let path_strings: Vec<String> = paths
            .iter()
            .map(|path| {
                path.iter()
                    .map(|&d| {
                        let c: char = d.into();
                        c
                    })
                    .collect()
            })
            .collect();
        assert_eq!(path_strings[0].len(), "RRRRDLLLLDDDDRRUURRDD".len());
        assert_eq!(path_strings[1].len(), "DDRRRRDDLLDRDRRR".len());
        assert_eq!(
            path_strings[2].len(),
            "RRRLDLLDDDDRRDDRRRRUULLLUURRRRDDDD".len()
        );
    }
}
