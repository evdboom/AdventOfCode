use std::collections::HashSet;

pub fn part_one(input: &[String]) -> Result<usize, String> {
    let mut min_steps = 0;
    for line in input {
        min_steps += calculate_shortest_sequence(line, 1);
    }
    Ok(min_steps)
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    Ok(calculate_shortest_sequence(&input.join(""), 6))
}

fn calculate_shortest_sequence(sequence: &str, min_size: usize) -> usize {
    let chars = sequence.as_bytes();

    for i in min_size..sequence.len() {
        // split the string into substring of length i and check if all non '?' are in the same position on each substring
        if chars.chunks(i).try_fold(vec![b'?'; i], |mut acc, chunk| {
            for (idx, c) in chunk.iter().enumerate() {
                if *c == b'?' {
                    continue;
                }

                if acc[idx] == b'?' {
                    acc[idx] = *c;
                    continue;
                }

                if acc[idx] != *c {
                    return None;
                }                
            }

            Some(acc)

        }).is_some() {
            return i;            
        }
    }
    sequence.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 16; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

        #[test]
    fn part_two_example() {
        let example = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 16; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }
}