use std::collections::HashMap;
use std::cmp::Reverse;

pub fn part_one(input: &[String]) -> Result<usize, String> {
    let order: HashMap<char, usize> = "roygbv".chars().enumerate().map(|(i, c)| (c, i)).collect();
    let mut position: usize = 0;

    let path = input[0].chars().collect::<Vec<char>>();
    let mut distance: usize = 0;

    for &c in &path {
        if let Some(&new_position) = order.get(&c) {
            let mut factor = 0;
            if &position >= &new_position {
                factor = 6;
            }
            let travelled = &new_position + factor - &position ;
            position = new_position;

            distance += travelled;
        }
    }

    Ok(distance)
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let order: HashMap<char, usize> = "roygbv".chars().enumerate().map(|(i, c)| (c, i)).collect();
    let mut position: usize = 0;

    let mut path = input[0].chars().map(|c| order[&c]).collect::<Vec<usize>>();
        
    path.sort_by_key(|&a| (a != 0, Reverse(a)));

    let mut distance: usize = 0;

    for &new_position in &path {
            let mut factor = 0;
            if &position >= &new_position {
                factor = 6;
            }
            let travelled = &new_position + factor - &position ;
            position = new_position;

            distance += travelled;    
    }

    Ok(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = "obbvb";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 16; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

    #[test]
    fn part_one_example_2() {
        let example = "roygbv";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 11; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

        #[test]
    fn part_one_example_3() {
        let example = "vbgyor";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 30; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

    #[test]
    fn part_one_example_4() {
        let example = "vvvvvv";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 35; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

    #[test]
    fn part_two_example() {
        let example = "rybryb";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 32; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }

    #[test]
    fn part_two_example_2() {
        let example = "vrvbvg";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 33; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }

    #[test]
    fn part_two_example_3() {
        let example = "groovyyoyo";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 55; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }

    #[test]
    fn part_two_example_4() {
        let example = "roygbvroygbvroygbv";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 103; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }
}
