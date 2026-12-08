pub fn part_one(input: &[String]) -> Result<usize, String> {
    let (seed, index, size) = parse_input(input);
    let password = solve_password(&seed, index, size);
    println!("Password: {}", password);

    Ok(0)
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let (seed, index, size) = parse_input(input);
    let password = solve_password(&seed, 100000000000000 + index, size);
    println!("Password: {}", password);

    Ok(0)
}

fn parse_input(input: &[String]) -> (String, usize, usize) {
    let seed = input[0].split(": ").collect::<Vec<&str>>()[1].to_string();
    let index = input[1].split(": ").collect::<Vec<&str>>()[1].parse::<usize>().unwrap();
    let size = input[2].split(": ").collect::<Vec<&str>>()[1].parse::<usize>().unwrap();
    (seed, index, size)
}

fn solve_password(seed: &str, index: usize, size: usize) -> String {    
    let mut chars: Vec<char> = vec![];
    for i in 0..size {
        let mut requested_index = index + i - 1;
                
        while requested_index >= seed.len() {
            let extra_length = requested_index + 1 - seed.len();
            let steps_required =
                ((2.0 * extra_length as f64 + 0.25).sqrt() - 0.5).ceil() as usize;

            let previous_step = steps_required - 1;
            let length_before = seed.len() + previous_step * (previous_step + 1) / 2;

            let offset = requested_index - length_before;
            let last_source_index = 2 * steps_required - 2;

            requested_index = last_source_index - offset;
        }

        chars.push(seed.chars().nth(requested_index).unwrap());
    }

    chars.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let password = solve_password("abcde", 60, 8);

        assert_eq!(password, "dceacbed");
    }

    #[test]
    fn part_two_example() {
        let password = solve_password("abcde", 100000000000060, 8);

        assert_eq!(password, "edebcaac");
    }
}