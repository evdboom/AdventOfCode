use std::{cmp::Reverse, collections::{BinaryHeap}};

pub fn part_one(input: &[String]) -> Result<usize, String> {
    let mut ids = vec![0usize];

    for id in input
        .iter()
        .map(|part| part.parse::<usize>().expect("Invalid number"))
    {
        if id >= ids.len() {
            ids.resize(id + 1, 0);
        }

        ids[id] += 1;
    }

    let mut counts = ids
        .iter()       
        .enumerate()        
        .filter(|(_, count)| **count  > 0)
        .map(|(id, count)| (*count, id))
        .collect::<BinaryHeap<_>>();

    let mut result = 1;
    for _ in 0..3 {
        if let Some((_count, id)) = counts.pop() {
            result *= id;
        }
    }

    Ok(result)

//     let mut ids = HashMap::new();
// for id in input.iter().map(|part| part.parse::<usize>().expect("Invalid number")) {
//     *ids.entry(id).or_insert(0) += 1;
// }

// let mut counts: Vec<_> = ids.iter().collect();

// counts
//     .sort_by(|a,b| b.1.cmp(a.1));
// Ok(counts
//     .iter()
//     .map(|(id, _)| *id)
//     .take(3)
//     .product())
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let mut ids = vec![0usize];

    for id in input
        .iter()
        .map(|part| part.parse::<usize>().expect("Invalid number"))
    {
        if id >= ids.len() {
            ids.resize(id + 1, 0);
        }

        ids[id] += 1;
    }

    let mut counts = ids
        .iter()       
        .enumerate()        
        .filter(|(_, count)| **count  > 0)
        .map(|(id, count)| (Reverse(*count), id))
        .collect::<BinaryHeap<_>>();

    let mut result = 1;
    for _ in 0..3 {
        if let Some((_count, id)) = counts.pop() {
            result *= id;
        }
    }

    Ok(result)

//     let mut ids = HashMap::new();
// for id in input.iter().map(|part| part.parse::<usize>().expect("Invalid number")) {
//     *ids.entry(id).or_insert(0) += 1;
// }

// let mut counts: Vec<_> = ids.iter().collect();

// counts
//     .sort_by(|a,b| a.1.cmp(b.1));
// Ok(counts
//     .iter()
//     .map(|(id, _)| *id)
//     .take(3)
//     .product())

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 186276; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

    #[test]
    fn part_two_example() {
        let example = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 193050; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }
}
