use std::collections::{HashMap, HashSet, VecDeque};

use grid_helper::grid::{Grid, Point};

pub fn part_one(input: &[String]) -> Result<usize, String> {
    let nodes = map_nodes(input);
    let size = nodes.len().isqrt();

    let (&corner, _) = nodes
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 2)
        .unwrap();


    let grid = map_grid(&nodes, size, corner, false);

    Ok(grid
        .get(&Point {
            x: grid.width() / 2,
            y: grid.width() / 2,
        })
        .unwrap()
        .unwrap())
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let nodes = map_nodes(input);
    let size = nodes.len().isqrt();
    for (&corner, _) in nodes
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2) {
            map_grid(&nodes, size, corner, true);
    }    

    Ok(0)
}

fn map_grid(nodes: &HashMap<usize, HashSet<usize>>, size: usize, corner: usize, print_nodes: bool) -> Grid<Option<usize>> {

    let mut grid = Grid::new(size, size, None);
    let mut added_nodes = HashMap::new();
    grid.set(Point { x: 0, y: 0 }, Some(corner));
    added_nodes.insert(corner, Point::new(0, 0));

    // eerste rij en kolom vullen met de buren van de hoek
    let neighbors = &nodes[&corner];  
    for (&neighbor, position) in neighbors.iter().zip([Point::new(1, 0), Point::new(0, 1)]) {
        grid.set(position, Some(neighbor));
        added_nodes.insert(neighbor, position);
    }

    let mut queue: VecDeque<usize> = nodes
        .keys()
        .copied()
        .filter(|node| !added_nodes.contains_key(node))
        .collect();

    while let Some(node) = queue.pop_front() {        
        let neighbors = &nodes[&node];
        let known_positions: Vec<Point> = neighbors
            .iter()
            .filter_map(|neighbor| added_nodes.get(neighbor).copied())
            .collect();

        if known_positions.is_empty() || neighbors.len() - known_positions.len() > 2 {
            queue.push_back(node);
            continue;
        }

        let candidates: Vec<Point> = adjacent_positions(known_positions[0], size)
            .filter(|position| {
                grid.get(position).is_some_and(|node| node.is_none())
                    && adjacent_positions(*position, size).count() == neighbors.len()
                    && known_positions
                        .iter()
                        .all(|known| position.is_adjacent(known))
            })
            .collect();

        match candidates.as_slice() {
            [position] => {
                grid.set(*position, Some(node));
                added_nodes.insert(node, *position);
            },
            _ => queue.push_back(node),
        }
    }

    if print_nodes {
        for node in [2026, 1, 2, 3] {
            if let Some(position) = added_nodes.get(&node) {
                println!("{node}: {position:?}");
            }
        }
    }

    grid
}

fn adjacent_positions(position: Point, size: usize) -> impl Iterator<Item = Point> {
    [
        position.up(),
        position.down(),
        position.left(),
        position.right(),
    ]
    .into_iter()
    .flatten()
    .filter(move |position| position.x < size && position.y < size)
}

fn map_nodes(input: &[String]) -> HashMap<usize, HashSet<usize>> {
    let mut result = HashMap::new();

    for line in input {
        let parts: Vec<&str> = line.split('-').collect();
        let node: usize = parts[0].parse().unwrap();
        let neighbors: Vec<usize> = parts[1].split(',').map(|s| s.parse().unwrap()).collect();

        result
            .entry(node)
            .or_insert_with(HashSet::new)
            .extend(&neighbors);
        for &neighbor in &neighbors {
            result
                .entry(neighbor)
                .or_insert_with(HashSet::new)
                .insert(node);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 6; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }
}
