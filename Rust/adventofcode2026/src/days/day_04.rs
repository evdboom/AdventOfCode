use std::collections::HashSet;

pub fn part_one(input: &[String]) -> Result<usize, String> {
    let mut min_steps = 0;
    for line in input {
        min_steps += calculate_shortest_sequence(line);
    }
    Ok(min_steps)
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    Ok(calculate_shortest_sequence(&input.join("")))
}

fn calculate_shortest_sequence(sequence: &str) -> usize {
    let chars = sequence.chars().collect::<Vec<char>>();
    let min_size = chars.iter().filter(|c| **c != '?').collect::<HashSet<&char>>().len();
    
    if min_size < 2 {
        return 1;
    }    
    for i in min_size..sequence.len() {
        // split the string into substring of length i and check if all non '?' are in the same position on each substring
        if chars.chunks(i).fold((true, vec!['?'; i]), |acc, chunk| {
            if !acc.0 {
                return acc;
            }
            let mut result = (true, acc.1.clone());
            for (idx, c) in chunk.iter().enumerate() {
                if *c == '?' {
                    continue;
                }

                if result.1[idx] == '?' {
                    result.1[idx] = *c;
                    continue;
                }

                result.0 = result.1[idx] == *c;
                if !result.0 {
                    break;
                }
            }

            result

        }).0 {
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