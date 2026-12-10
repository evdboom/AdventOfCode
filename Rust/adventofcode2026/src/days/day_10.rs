use std::{cmp::Ordering, collections::{BinaryHeap, HashMap, HashSet, VecDeque}};
use grid_helper::grid::{Grid, Point};

#[derive(PartialEq, Eq)]
struct State {
    distance: usize,
    positions: Vec<Point>,
    steps: usize
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.distance + other.steps).cmp(&(self.distance + self.steps))
    }
}

pub fn part_one(input: &[String]) -> Result<usize, String> {
    let grids = parse_grids(input);
    
    Ok(grids.iter().map(|grid| {
        let start = grid
            .iter()
            .filter(|c| c.value == '@')
            .map(|c| c.point)
            .collect::<Vec<_>>();
        let mut total_steps = 0;
        for robot in start {
            total_steps += calculate_route(grid, &robot);
        }
        total_steps
    }).product())    
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let grids = parse_grids(input);
    Ok(grids.iter().map(|grid| {
        let start = grid
            .iter()
            .filter(|c| c.value == '@')
            .map(|c| c.point)
            .collect::<Vec<_>>();
        find_shortest_route(grid, start)
    }).product()) 
}

fn calculate_route(grid: &Grid<char>, start: &Point) -> usize {
    let mut queue = VecDeque::new();
    let mut visisted = HashSet::new();

    visisted.insert(start.clone());
    queue.push_back((start.clone(), 0));

    while let Some((current, steps)) = queue.pop_front() {
        if grid.get(&current).unwrap() == &'S' {
            return steps;
        }

        let directions = grid.get_filtered_directions(&current, |c| c == &'.' || c == &'S' || c == &'@');
        for direction in directions {
            if let Some(new_point) = grid.try_get_direction(&current, &direction, |c| c == &'.' || c == &'S' || c == &'@') {
                if visisted.insert(new_point) {
                    queue.push_back((new_point, steps + 1));
                }
            }
        }
    }

    0
}

fn find_shortest_route(grid: &Grid<char>, start: Vec<Point>) -> usize {
    let mut queue = BinaryHeap::new();
    let mut visited = HashSet::new();
    let mut distance_per_point = HashMap::new();
    let mut min_steps = usize::MAX;

    let state = State{
        distance: 0,
        positions: start.clone(),
        steps: 0
    };

    queue.push(state);

    while let Some(current) = queue.pop() {
        if !visited.insert(current.positions.clone()) {
            continue;
        }

        if current.steps + current.distance >= min_steps {
            continue;
        }

        if current.positions.iter().all(|point| grid.get(point).unwrap() == &'S') {
            min_steps = current.steps;
            continue;
        }

        let directions = current.positions.iter().fold(HashSet::new(), |mut acc, point| {
            let options = grid.get_filtered_directions(&point, |c| c != &'#');
            for option in options {
                acc.insert(option);
            }
            acc
        });        
        
        for direction in &directions {
            let mut new_position = vec![];
            let mut max_distance = 0;
            for point in current.positions.iter() {
                if let Some(new_point) = grid.try_get_direction(&point, direction, |c| c != &'#') {
                    new_position.push(new_point);
                } else {
                    new_position.push(point.clone());
                }
            }

            for point in new_position.iter() {
                let distance = distance_per_point.entry(point.clone()).or_insert_with(|| calculate_route(grid, point));
                if *distance > max_distance {
                    max_distance = *distance;
                }
            }
        
            if current.steps + max_distance >= min_steps {
                continue;
            }

            queue.push(State {
                distance: max_distance,
                positions: new_position,
                steps: current.steps + 1,
            });            
        }
    
    }
    min_steps
}

    

fn parse_grids(input: &[String]) -> Vec<Grid<char>> {   
    input.iter().fold(vec![vec![]], |mut grids, line| {
        if line.is_empty() {
            grids.push(vec![]);
        } else {
            grids.last_mut().unwrap().push(line.clone());
        }
        grids
    }).iter().map(|chunk| {
            Grid::from_array(chunk, |c| c)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let result = part_one(&input).unwrap();
        let expected = 48384; 
        assert_eq!(result, expected);
    }

    #[test]
    fn part_two_example() {
        let example = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let result = part_two(&input).unwrap();
        let expected = 11424; 
        assert_eq!(result, expected);
    }
}