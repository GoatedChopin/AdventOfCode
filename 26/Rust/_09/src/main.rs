use std::{
    collections::{HashMap, HashSet},
    fmt, fs,
};

#[derive(Clone, Copy, Eq, PartialEq)]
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

fn relative_coordinate(row: usize, col: usize, index: usize) -> (usize, usize) {
    match index % 4 {
        0 => (row.saturating_sub(1), col),
        1 => (row + 1, col),
        2 => (row, col.saturating_sub(1)),
        3 => (row, col + 1),
        _ => (row, col),
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Ports {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

impl Ports {
    const ALL: [Ports; 6] = [
        Ports {
            up: true,
            down: true,
            left: false,
            right: false,
        },
        Ports {
            up: true,
            down: false,
            left: true,
            right: false,
        },
        Ports {
            up: true,
            down: false,
            left: false,
            right: true,
        },
        Ports {
            up: false,
            down: true,
            left: true,
            right: false,
        },
        Ports {
            up: false,
            down: true,
            left: false,
            right: true,
        },
        Ports {
            up: false,
            down: false,
            left: true,
            right: true,
        },
    ];

    fn new(up: bool, down: bool, left: bool, right: bool) -> Self {
        Self {
            up,
            down,
            left,
            right,
        }
    }

    fn cost(&self) -> usize {
        if !self.is_constrained() {
            return 0;
        }
        match (self.up, self.down, self.left, self.right) {
            (true, true, _, _) => 2,  // '|',
            (true, _, true, _) => 13, // 'J',
            (true, _, _, true) => 11, // 'L',
            (_, true, true, _) => 7,  // '7',
            (_, true, _, true) => 5,  // 'F',
            (_, _, true, true) => 3,  // '-',
            _ => 0,
        }
    }

    fn valid_shapes(&self) -> Vec<Ports> {
        Ports::ALL
            .iter()
            .filter(|p| {
                if !self.up && p.up {
                    return false;
                }
                if !self.down && p.down {
                    return false;
                }
                if !self.left && p.left {
                    return false;
                }
                if !self.right && p.right {
                    return false;
                }
                true
            })
            .map(|p| *p)
            .collect()
    }

    fn count_open(&self) -> usize {
        [self.up, self.down, self.left, self.right]
            .into_iter()
            .map(|b| if b { 1 } else { 0 })
            .sum()
    }

    fn is_constrained(&self) -> bool {
        let open = self.count_open();
        open == 2 || open == 0
    }

    fn show_open(&self) -> String {
        format!(
            "Up: {}, Down: {}, Left: {}, Right: {}",
            self.up, self.down, self.left, self.right
        )
    }

    fn update(&mut self, neighbors: [Option<Ports>; 4]) -> Result<bool, &'static str> {
        if self.count_open() < 2 {
            return Err("No valid shapes");
        }

        let mut changed = false;

        let mut up_constrained = false;
        let mut down_constrained = false;
        let mut left_constrained = false;
        let mut right_constrained = false;

        // First, if the neighbor doesn't exist or is already closed, we know we can't connect
        if let Some(up) = neighbors[0] {
            if !up.down && self.up {
                self.up = false;
                changed = true;
            }
            if up.is_constrained() && up.down {
                up_constrained = true;
            }
        } else if self.up {
            self.up = false;
            changed = true;
        }
        if let Some(down) = neighbors[1] {
            if !down.up && self.down {
                self.down = false;
                changed = true;
            }
            if down.is_constrained() && down.up {
                down_constrained = true;
            }
        } else if self.down {
            self.down = false;
            changed = true;
        }
        if let Some(left) = neighbors[2] {
            if !left.right && self.left {
                self.left = false;
                changed = true;
            }
            if left.is_constrained() && left.right {
                left_constrained = true;
            }
        } else if self.left {
            self.left = false;
            changed = true;
        }
        if let Some(right) = neighbors[3] {
            if !right.left && self.right {
                self.right = false;
                changed = true;
            }
            if right.is_constrained() && right.left {
                right_constrained = true;
            }
        } else if self.right {
            self.right = false;
            changed = true;
        }

        if [
            up_constrained,
            down_constrained,
            left_constrained,
            right_constrained,
        ]
        .into_iter()
        .map(|b| if b { 1 } else { 0 })
        .sum::<usize>()
            > 2
        {
            return Err("Unsolvable collapse");
        }

        // second, if the 2 particular neighbors are constrained (only 2 open ports), we know we have to close our other ports.
        match (
            up_constrained,
            down_constrained,
            left_constrained,
            right_constrained,
        ) {
            (true, true, _, _) => {
                if self.right || self.left {
                    changed = true;
                }
                self.left = false;
                self.right = false;
            }
            (true, _, true, _) => {
                if self.down || self.right {
                    changed = true;
                }
                self.down = false;
                self.right = false;
            }
            (true, _, _, true) => {
                if self.down || self.left {
                    changed = true;
                }
                self.down = false;
                self.left = false;
            }
            (_, true, true, _) => {
                if self.up || self.right {
                    changed = true;
                }
                self.up = false;
                self.right = false;
            }
            (_, true, _, true) => {
                if self.up || self.left {
                    changed = true;
                }
                self.up = false;
                self.left = false;
            }
            (_, _, true, true) => {
                if self.up || self.down {
                    changed = true;
                }
                self.up = false;
                self.down = false;
            }
            _ => {}
        }

        Ok(changed)
    }
}

impl From<char> for Ports {
    fn from(value: char) -> Self {
        let (up, down, left, right) = match value {
            '|' => (true, true, false, false),
            'J' => (true, false, true, false),
            'L' => (true, false, false, true),
            '7' => (false, true, true, false),
            'F' => (false, true, false, true),
            '-' => (false, false, true, true),
            '#' => (false, false, false, false),
            '.' => (true, true, true, true),
            _ => (true, true, true, true),
        };
        Self {
            up,
            down,
            left,
            right,
        }
    }
}

impl fmt::Display for Ports {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ports = [self.up, self.down, self.left, self.right];
        let sum: usize = ports.iter().map(|b| if *b { 1 } else { 0 }).sum();
        if sum > 2 {
            return write!(f, "{}", ".");
        }
        if sum == 0 {
            return write!(f, "{}", "#");
        }
        let c = match (self.up, self.down, self.left, self.right) {
            (true, true, _, _) => '|',
            (true, _, true, _) => 'J',
            (true, _, _, true) => 'L',
            (_, true, true, _) => '7',
            (_, true, _, true) => 'F',
            (_, _, true, true) => '-',
            _ => panic!("Bad ports"),
        };
        write!(f, "{}", c)
    }
}

#[derive(Clone)]
struct Mainboard {
    grid: Vec<Vec<Ports>>,
}

impl Mainboard {
    fn cost(&self) -> usize {
        let mut cost = 0;

        for (r, row) in self.grid.iter().enumerate() {
            for (c, val) in row.iter().enumerate() {
                let trace_cost = val.cost();
                let positional_cost = 1 + r + (c * 1000);
                cost += trace_cost * positional_cost;
            }
        }

        cost
    }

    fn neighbors(&self, row: usize, col: usize) -> [Option<Ports>; 4] {
        // Up, Down, Left, Right
        let mut n = [None, None, None, None];
        if (row.saturating_sub(1), col) != (row, col) {
            n[0] = Some(self.grid[row.saturating_sub(1)][col]);
        }
        if row + 1 < self.grid.len() {
            n[1] = Some(self.grid[row + 1][col]);
        }
        if (row, col.saturating_sub(1)) != (row, col) {
            n[2] = Some(self.grid[row][col.saturating_sub(1)]);
        }
        if col + 1 < self.grid[0].len() {
            n[3] = Some(self.grid[row][col + 1])
        }
        n
    }

    fn restore(&mut self, original: Vec<(usize, usize, Ports)>) {
        let mut visited = HashSet::new();
        for (row, col, ports) in original {
            if visited.contains(&(row, col)) {
                continue;
            }
            visited.insert((row, col));
            self.grid[row][col] = ports;
        }
    }

    fn has_bad_loop(&self) -> bool {
        let mut visited = HashSet::new();
        for (r, row) in self.grid.iter().enumerate() {
            for (c, val) in row.iter().enumerate() {
                if val.count_open() != 2 || visited.contains(&(r, c)) {
                    continue;
                }
                let start = (r, c);
                visited.insert(start);
                let mut queue: Vec<((usize, usize), Option<Direction>)> =
                    Vec::from([(start, None)]);
                while let Some(((row, col), current_direction)) = queue.pop() {
                    let ports = self.grid[row][col];
                    let n = self.neighbors(row, col);
                    for ((i, neighbor), relevant_port) in n.into_iter().enumerate().zip([
                        ports.up,
                        ports.down,
                        ports.left,
                        ports.right,
                    ]) {
                        if !relevant_port {
                            continue;
                        }
                        let new_direction = Direction::ALL[i];
                        if Some(new_direction.opposite()) == current_direction {
                            continue;
                        }
                        let Some(neighbor_ports) = neighbor else {
                            return false;
                        };
                        let matching_port = match i {
                            0 => neighbor_ports.down,
                            1 => neighbor_ports.up,
                            2 => neighbor_ports.right,
                            3 => neighbor_ports.left,
                            _ => neighbor_ports.down,
                        };
                        if !matching_port {
                            return false;
                        }
                        if neighbor_ports.count_open() != 2 {
                            continue;
                        }
                        let new_coord = relative_coordinate(row, col, i);
                        if visited.contains(&new_coord) {
                            return true;
                        }
                        visited.insert(new_coord);
                        queue.push((new_coord, Some(new_direction)));
                    }
                }
            }
        }
        false
    }

    fn is_one_loop(&self) -> bool {
        if !self.grid.iter().flatten().all(|p| p.is_constrained()) {
            return false;
        }
        let mut visited = HashSet::from([(0, 0)]);
        let mut queue = Vec::from([(0, 0)]);
        while !queue.is_empty() {
            let Some((row, col)) = queue.pop() else {
                continue;
            };
            let ports = self.grid[row][col];
            let n = self.neighbors(row, col);
            for ((i, neighbor), relevant_port) in
                n.into_iter()
                    .enumerate()
                    .zip([ports.up, ports.down, ports.left, ports.right])
            {
                if !relevant_port {
                    continue;
                }
                let Some(neighbor_ports) = neighbor else {
                    return false;
                };
                let matching_port = match i {
                    0 => neighbor_ports.down,
                    1 => neighbor_ports.up,
                    2 => neighbor_ports.right,
                    3 => neighbor_ports.left,
                    _ => neighbor_ports.down,
                };
                if !matching_port {
                    return false;
                }
                let new_coord = relative_coordinate(row, col, i);
                if visited.contains(&new_coord) {
                    continue;
                }
                visited.insert(new_coord);
                queue.push(new_coord);
            }
        }

        visited.len() == (self.grid.len() * self.grid[0].len() - self.obstructions())
    }

    fn obstructions(&self) -> usize {
        self.grid
            .iter()
            .map(|row| {
                row.iter()
                    .map(|ports| if ports.count_open() == 0 { 1 } else { 0 })
                    .sum::<usize>()
            })
            .sum()
    }

    fn collapse(&mut self) -> Result<bool, &'static str> {
        let mut progress = true;
        let mut unsolvable = false;
        let mut changed_ports = Vec::new();
        while progress {
            progress = false;
            let snapshot = self.clone();
            // First, correct the neighbors and ports of each coordinate on the grid
            for (r, row) in self.grid.iter_mut().enumerate() {
                for (c, ports) in row.iter_mut().enumerate() {
                    if ports.count_open() == 0 {
                        continue;
                    }
                    // Up, Down, Left, Right
                    let cell_neighbors = snapshot.neighbors(r, c);
                    let original = ports.clone();
                    if let Ok(p) = ports.update(cell_neighbors) {
                        if p {
                            changed_ports.push((r, c, original));
                            progress = true;
                        }
                    } else {
                        unsolvable = true;
                    }
                }
            }
        }

        if unsolvable {
            self.restore(changed_ports);
            return Err("Unsolvable");
        }

        if self.is_one_loop() {
            return Ok(true);
        }
        if self.has_bad_loop() {
            return Err("Bad loop");
        }
        Ok(false)
    }

    fn solve(&mut self) -> Result<(), &'static str> {
        // Iterate over the grid. Try every valid shape.
        // If you can collapse the grid after adding the constraint
        // OR if you can solve the grid after adding the constraint
        // ...then you've solved it.
        let rows = self.grid.len();
        let cols = self.grid[0].len();
        for r in 0..rows {
            for c in 0..cols {
                let ports = self.grid[r][c];
                if ports.is_constrained() {
                    continue;
                }
                let valid_shapes = ports.valid_shapes();
                if valid_shapes.is_empty() {
                    return Err("No valid shapes at point");
                }
                for valid_shape in valid_shapes {
                    let saved = self.grid.clone();
                    self.grid[r][c] = valid_shape;
                    match self.collapse() {
                        Ok(true) => return Ok(()),
                        Ok(false) => {
                            if self.solve().is_ok() {
                                return Ok(());
                            }
                        }
                        Err(_) => {}
                    }
                    self.grid = saved;
                }
                return Err("No shape fits this cell");
            }
        }
        if self.is_one_loop() {
            return Ok(());
        }
        if self.has_bad_loop() {
            return Err("Bad loop");
        }
        Err("No solution found")
    }
}

impl fmt::Display for Mainboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.grid.iter() {
            for ports in row {
                write!(f, "{}", ports)?;
            }
            write!(f, "\n")?;
        }
        write!(f, "\n")?;
        Ok(())
    }
}

fn read_input(path: &str) -> Mainboard {
    let s = fs::read_to_string(path).expect("Input file must exist");
    let grid = s
        .trim()
        .lines()
        .map(|line| line.trim().chars().map(|c| c.into()).collect())
        .collect();
    Mainboard { grid }
}

fn part_one(mainboard: Mainboard) -> usize {
    let mut mainboard = mainboard;
    println!("Before:\n{}", mainboard);
    let _ = mainboard.collapse();
    println!("After:\n{}", mainboard);
    mainboard.cost()
}

fn part_two(mainboard: Mainboard) -> usize {
    let mut mainboard = mainboard;
    if mainboard.collapse().is_err() {
        panic!("Unsolvable input on part 2");
    }
    if let Err(message) = mainboard.solve() {
        println!("\n{}\n", mainboard);
        panic!("{}", message);
    }
    println!("\n{}\n", mainboard);
    mainboard.cost()
}

fn main() {
    let mainboard = read_input("input.txt");
    println!("Part one: {}", part_one(mainboard.clone()));
    println!("Part two: {}", part_two(mainboard));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(Ports::from('J').cost(), 13);

        let tiny = read_input("tiny.txt");
        assert_eq!(part_one(tiny), 50104);

        let mainboard = read_input("test.txt");
        assert_eq!(part_one(mainboard), 290521);

        let big = read_input("big.txt");
        assert_eq!(part_one(big), 1853455);
    }

    #[test]
    fn test_part_two() {
        let mainboard = read_input("test.txt");
        assert_eq!(part_two(mainboard), 662985);

        let big = read_input("big.txt");
        assert_eq!(part_two(big), 2663193);
    }
}
