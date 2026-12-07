use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Operation {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(char, char),
    Octal,
    Backspace,
}


pub fn part_one(input: &[String]) -> Result<usize, String> {
    let operations = parse_input(&input[0]);
    let mut unique = HashSet::new();
    let mut queue = VecDeque::new();

    unique.insert(0);
    queue.push_back((0, 1));

    while let Some((current, step)) = queue.pop_front() {
        apply_operations(current, step, 3, 0, &operations, &mut unique, &mut queue);    
    }
    
    Ok(unique.iter().sum())
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let operations = parse_input(&input[0]);
    let mut unique = HashSet::new();
    let mut queue = VecDeque::new();

    unique.insert(0);
    queue.push_back((0, 1));

    while let Some((current, step)) = queue.pop_front() {
        apply_operations(current, step, 0, 9999, &operations, &mut unique, &mut queue);    
    }

    Ok(unique.iter().sum())
}

fn apply_operations(current: usize, step: usize,  max_steps: usize, max_value: usize, operations: &[Operation], unique: &mut HashSet<usize>, queue: &mut VecDeque<(usize, usize)>) { 
    for operation in operations {
        let result;
        match operation {
            Operation::Append(value) => {
                result = append(current, *value);
            },
            Operation::Multiply(value) => {
                result = multiply(current, *value);
            },
            Operation::Divide(value) => {
                result = divide(current, *value);
            },
            Operation::Replace(from, to) => {
                result = replace(current, *from, *to);
            } 
            Operation::Octal => {
                result = octal(current);
            },
            Operation::Backspace => {
                result = backspace(current);
            },
        }

        if max_value > 0 && result > max_value {
            continue;
        }
        if !unique.insert(result) {
            continue;
        }
        if max_steps > 0 && step >= max_steps {
            continue;
        }
        queue.push_back((result, step + 1));
    }
}

fn parse_input(input: &str) -> Vec<Operation> {
    input
        .split(" ")
        .map(|s| {            
                let value = &s[1..s.len()-1];

                if value.starts_with('*') {
                    return Operation::Multiply(value[1..].parse().unwrap());
                }
                if value.starts_with('/') {
                    return Operation::Divide(value[1..].parse().unwrap());
                }
                if value.contains("->") {
                    let parts: Vec<&str> = value.split("->").collect();
                    return Operation::Replace(parts[0].chars().next().unwrap(), parts[1].chars().next().unwrap());
                }
                if value == "oct" {
                    return Operation::Octal;
                }
                if value == "bksp" {
                    return Operation::Backspace;
                }
                return Operation::Append(value.parse().unwrap());            
        })
        .collect()
}

fn append(current: usize, next: usize) -> usize {
    if current == 0 {
        return next;
    }

    let mut result = current.to_string();
    result.push_str(&next.to_string());
    result.parse().unwrap_or(0)
}

fn multiply(current: usize, next: usize) -> usize {    
    current * next
}

fn divide(current: usize, next: usize) -> usize {
    current / next
}

fn replace(current: usize, from: char, to: char) -> usize {
    current.to_string().replace(from, &to.to_string()).parse().unwrap_or(0)
}

fn octal(current: usize) -> usize {
    let octal_str = format!("{:o}", current);
    octal_str.parse().unwrap_or(0)
}

fn backspace(current: usize) -> usize {
    let mut chars: Vec<char> = current.to_string().chars().collect();
    chars.pop();
    chars.into_iter().collect::<String>().parse().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 4268; // Replace with the puzzle's example answer.
        assert_eq!(part_one(&input).unwrap(), expected);
    }

    #[test]
    fn part_two_example() {
        let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let expected = 35332647; // Replace with the puzzle's example answer.
        assert_eq!(part_two(&input).unwrap(), expected);
    }
}