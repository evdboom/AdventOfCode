use std::collections::HashSet;

use grid_helper::grid::{Direction, Grid, Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Neighbour {
    #[default]
    Closed,
    Unknown,
    Open
}

struct Decision {
    point: Point,
    remaining: std::vec::IntoIter<char>,
    checkpoint: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tile {
    point: Point,
    value: char,
    left: Neighbour,
    right: Neighbour,
    up: Neighbour,
    down: Neighbour,
}

impl Tile {
    pub fn new(point: Point, value: char) -> Self {
        Self {
            point,
            value,
            left: Neighbour::Closed,
            right: Neighbour::Closed,
            up: Neighbour::Closed,
            down: Neighbour::Closed,
        }
    }

    pub fn has_unknown_in_path(&self) -> bool {
        match self.value {
            'F' => self.right == Neighbour::Unknown || self.down == Neighbour::Unknown,
            'J' => self.left == Neighbour::Unknown || self.up == Neighbour::Unknown,
            'L' => self.right == Neighbour::Unknown || self.up == Neighbour::Unknown,
            '7' => self.left == Neighbour::Unknown || self.down == Neighbour::Unknown,
            '-' => self.left == Neighbour::Unknown || self.right == Neighbour::Unknown,
            '|' => self.up == Neighbour::Unknown || self.down == Neighbour::Unknown,
            _ => panic!("Tile is not placed yet")
        }
    }

    pub fn get_open_directions(&self) -> Vec<Direction> {
        let mut directions = vec![];
        if self.left == Neighbour::Open {
            directions.push(Direction::Left(self.point.left().unwrap()));
        }
        if self.right == Neighbour::Open {
            directions.push(Direction::Right(self.point.right().unwrap()));
        }
        if self.up == Neighbour::Open {
            directions.push(Direction::Up(self.point.up().unwrap()));
        }
        if self.down == Neighbour::Open {
            directions.push(Direction::Down(self.point.down().unwrap()));
        }
        directions
    }

    pub fn get_options(&self) -> Vec<char> {
        if self.value != '.' {
            return vec![]
        }

        let mut options = vec![];
        if self.left != Neighbour::Closed && self.up != Neighbour::Closed && self.right != Neighbour::Open && self.down != Neighbour::Open {
            options.push('J');
        }
        if self.right != Neighbour::Closed && self.up != Neighbour::Closed && self.left != Neighbour::Open && self.down != Neighbour::Open {
            options.push('L');
        }
        if self.left != Neighbour::Closed && self.down != Neighbour::Closed && self.right != Neighbour::Open && self.up != Neighbour::Open {
            options.push('7');
        }
        if self.right != Neighbour::Closed && self.down != Neighbour::Closed && self.left != Neighbour::Open && self.up != Neighbour::Open {
            options.push('F');
        }
        if self.left != Neighbour::Closed && self.right != Neighbour::Closed && self.up != Neighbour::Open && self.down != Neighbour::Open {
            options.push('-');
        }
        if self.up != Neighbour::Closed && self.down != Neighbour::Closed && self.left != Neighbour::Open && self.right != Neighbour::Open {
            options.push('|');
        }

        options
    }

    pub fn set_options(&mut self, grid: &Grid<Tile>) {
        let neighbours = grid.get_adjacent_with_direction(&self.point);

        for neighbour in neighbours {
            match neighbour {
                Direction::Left(point) => {
                    let value = grid.get(&point).unwrap();
                    self.left = match value.value {
                        '.' => Neighbour::Unknown,
                        '-' => Neighbour::Open,
                        'L' => Neighbour::Open,
                        'F' => Neighbour::Open,
                        _ => Neighbour::Closed,
                    };                
                },
                Direction::Right(point) => {
                    let value = grid.get(&point).unwrap();
                    self.right = match value.value {
                        '.' => Neighbour::Unknown,
                        '-' => Neighbour::Open,
                        'J' => Neighbour::Open,
                        '7' => Neighbour::Open,
                        _ => Neighbour::Closed,
                    };
                },
                Direction::Up(point) => {
                    let value = grid.get(&point).unwrap();
                    self.up = match value.value {
                        '.' => Neighbour::Unknown,
                        '|' => Neighbour::Open,
                        '7' => Neighbour::Open,
                        'F' => Neighbour::Open,
                        _ => Neighbour::Closed,
                    };
                },
                Direction::Down(point) => {
                    let value = grid.get(&point).unwrap();
                    self.down = match value.value {
                        '.' => Neighbour::Unknown,
                        '|' => Neighbour::Open,
                        'J' => Neighbour::Open,
                        'L' => Neighbour::Open,
                        _ => Neighbour::Closed,
                    };
                },
            }
        }
    }

    pub fn get_result_value(&self) -> usize {
        let factor = 1 + 1000 * self.point.x + self.point.y;

        let value = match self.value {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        };

        factor * value
    }
}



pub fn part_one(input: &[String]) -> Result<usize, String> {
    let mut grid = Grid::from_array_with_point(input, |p, c| Tile::new(p, c));
    solve(&mut grid, 0);
    
    let result = grid.iter().fold(0, | value, cell | {
        value + cell.value.get_result_value()
    });
    
    Ok(result)
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let mut grid = Grid::from_array_with_point(input, |p, c| Tile::new(p, c));
    let required = grid.iter()
        .filter(|cell| cell.value.value != '#')
        .count();
    solve(&mut grid, required);
    
    let result = grid.iter().fold(0, | value, cell | {
        value + cell.value.get_result_value()
    });
    
    Ok(result)
}

fn is_loop_closed(grid: &Grid<Tile>, point: &Point, visited: &mut HashSet<Point>) -> bool {
    // Visit the whole component so a batch checks each path only once.
    let mut pending = vec![*point];
    let mut closed = true;
    visited.insert(*point);

    while let Some(point) = pending.pop() {
        let mut tile = *grid.get(&point).unwrap();
        tile.set_options(grid);

        if tile.has_unknown_in_path() {
            closed = false;
        }

        for direction in tile.get_open_directions() {
            let next = direction.point();
            if visited.insert(next) {
                pending.push(next);
            }
        }
    }

    closed
}

fn has_premature_loop(grid: &Grid<Tile>, points: &[Point], required: usize) -> bool {
    let mut visited = HashSet::new();
    for point in points {
        if visited.contains(point) {
            continue;
        }

        let mut tile = *grid.get(point).unwrap();
        tile.set_options(grid);
        if tile.has_unknown_in_path() {
            continue;
        }

        let before = visited.len();
        if is_loop_closed(grid, point, &mut visited) && visited.len() - before != required {
            return true;
        }
    }

    false
}

fn try_place_tiles(grid: &mut Grid<Tile>, placed: &mut Vec<Point>) -> Result<usize, ()> {
    let mut to_set = Vec::new();
    for cell in grid.iter().filter(|cell| cell.value.value == '.') {
        let mut tile = cell.value;
        tile.set_options(grid);
        match tile.get_options().as_slice() {
            [] => return Err(()),
            [option] => to_set.push((cell.point, *option)),
            _ => {}
        }
    }

    let count = to_set.len();
    for (point, option) in to_set {
        // Earlier placements in this batch may contradict this forced option.
        let mut tile = Tile::new(point, '.');
        tile.set_options(grid);
        if !tile.get_options().contains(&option) {
            return Err(());
        }

        grid.set(point, Tile::new(point, option));
        placed.push(point);
    }

    Ok(count)
}

fn undo_tiles(grid: &mut Grid<Tile>, placed: &mut Vec<Point>, checkpoint: usize) {
    for point in placed.drain(checkpoint..) {
        grid.set(point, Tile::new(point, '.'));
    }
}

fn solve(grid: &mut Grid<Tile>, required: usize) -> bool {
    let mut decisions = Vec::new();
    let mut placed = Vec::new();

    loop {
        let valid = loop {
            let before = placed.len();
            match try_place_tiles(grid, &mut placed) {
                Err(()) => break false,
                Ok(0) => break true,
                Ok(_) => {
                    if required != 0 && has_premature_loop(grid, &placed[before..], required) {
                        break false;
                    }
                }
            }
        };

        if valid {
            if required == 0 {
                return true;
            }

            let next = grid.iter()
                .filter(|cell| cell.value.value == '.')
                .map(|cell| {
                    let mut tile = cell.value;
                    tile.set_options(grid);
                    (cell.point, tile.get_options())
                })
                .min_by_key(|(_, options)| options.len());

            if let Some((point, options)) = next {
                decisions.push(Decision {
                    point,
                    remaining: options.into_iter(),
                    checkpoint: placed.len(),
                });
            } else if let Some(cell) = grid.iter().find(|cell| cell.value.value != '#') {
                let mut visited = HashSet::new();
                if is_loop_closed(grid, &cell.point, &mut visited) && visited.len() == required {
                    return true;
                }
            }
        }

        loop {
            let Some(decision) = decisions.last_mut() else {
                undo_tiles(grid, &mut placed, 0);
                return false;
            };
            let point = decision.point;
            // Undo the guess and every forced placement it led to.
            undo_tiles(grid, &mut placed, decision.checkpoint);

            let Some(option) = decision.remaining.next() else {
                decisions.pop();
                continue;
            };
            grid.set(point, Tile::new(point, option));
            placed.push(point);

            if has_premature_loop(grid, &[point], required) {
                continue;
            }

            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = "...#..
......
F...F.
L..7..
......
...#..";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let result = part_one(&input).unwrap();
        let expected = 290521; 
        assert_eq!(result, expected);
    }

    #[test]
    fn part_one_example_2() {
        let example = "F-7
|#|
L-J";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let result = part_one(&input).unwrap();
        let expected = 50104; 
        assert_eq!(result, expected);
    }

    #[test]
    fn part_two_example() {
        let example = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let result = part_two(&input).unwrap();
        let expected = 662985; 
        assert_eq!(result, expected);
    }

    #[test]
    fn part_two_example_2() {
        let example = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let result = part_two(&input).unwrap();
        let expected = 2663193; 
        assert_eq!(result, expected);
    }
    
}