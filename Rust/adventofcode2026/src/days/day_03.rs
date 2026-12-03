use grid_helper::grid::{Grid, Point};

pub fn part_one(input: &[String]) -> Result<usize, String> {
    let grid = Grid::from_array(input, |c| c == '#');

    let mut squares = 0;

    for cell in grid.iter() {
        if cell.value {
            let distance_to_edge_x = grid.width() - cell.point.x - 1;
            let distance_to_edge_y = grid.height() - cell.point.y - 1;            
            let min_distance = distance_to_edge_x.min(distance_to_edge_y);

            for i in 1..=min_distance {
                squares += get_squares(&grid, &cell.point, i, 0);
            }
        }
    }

    Ok(squares)
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let grid = Grid::from_array(input, |c| c == '#');

    let mut squares = 0;

    for cell in grid.iter() {
        if cell.value {            
            let distance_to_edge_x = grid.width() - cell.point.x - 1;
            let distance_to_edge_y = grid.height() - cell.point.y - 1;            
            let min_distance = distance_to_edge_x.min(distance_to_edge_y);            
            let max_rotation = cell.point.x.min(grid.height() - cell.point.y - 1);

            for i in 1..=min_distance {                                
                squares += get_squares(&grid, &cell.point, i, max_rotation);                
            }
        }
    }

    Ok(squares)
}

fn get_squares(grid: &Grid<bool>, point: &Point, distance: usize, max_rotation: usize) -> usize {
    let mut count = 0;

    for i in 0..=max_rotation {
        let top_right = Point::new(point.x + distance, point.y + i);
        let bottom_left = Point::new(point.x - i, point.y + distance);
        let bottom_right = Point::new(point.x + distance - i, point.y + distance + i);

        if !matches!(grid.get(&top_right), Some(true)) {
            continue;
        }
        if !matches!(grid.get(&bottom_left), Some(true)) {
            continue;
        }
        if !matches!(grid.get(&bottom_right), Some(true)) {
            continue;
        }
        count += 1;
    }

    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = ".##..
.##.#
.....
#.##.
..##.";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 2; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

    #[test]
    fn part_one_example_2() {
        let example = "#.#.#
.....
#.#.#
.....
#.#.#";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 5; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

    #[test]
    fn part_one_example_3() {
        let example = "#####
#####
#####
#####
#####";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 30; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

        #[test]
    fn part_two_example() {
        let example = "..#..
.....
#...#
.....
..#..";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 1; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }

    #[test]
    fn part_two_example_2() {
        let example = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 6; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }

    #[test]
    fn part_two_example_3() {
        let example = "#######
#######
#######
#######
#######
#######
#######";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 196; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }

        #[test]
    fn part_two_example_4() {
        let example = "....#..
.......
#......
.......
......#
.......
..#....#";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 1; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }
}