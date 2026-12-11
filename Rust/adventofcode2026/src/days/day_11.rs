use std::collections::BTreeMap;

enum Instruction {
    Add(isize, Option<Condition>),
    Sub(isize, Option<Condition>),    
}

enum Condition {
    Greater(isize),
    Less(isize),
}

#[derive(Hash, Eq, PartialEq, Debug, Clone, Copy)]
struct Range {
    start: isize,
    end: isize,
    count: usize,
}

impl Range {
    fn new(start: isize, end: isize, count: usize) -> Self {
        Range { start, end, count }
    }

    /// Returns (part where condition holds, part where it fails).
    fn split_at_less(&self, value: isize) -> (Option<Range>, Option<Range>) {
        if value <= self.start {
            (None, Some(*self))
        } else if value > self.end {
            (Some(*self), None)
        } else {
            (Some(Range::new(self.start, value - 1, self.count)), Some(Range::new(value, self.end, self.count)))
        }
    }

    /// Returns (part where condition holds, part where it fails).
    fn split_at_greater(&self, value: isize) -> (Option<Range>, Option<Range>) {
        if value < self.start {
            (Some(*self), None)
        } else if value >= self.end {
            (None, Some(*self))
        } else {
            (Some(Range::new(value + 1, self.end, self.count)), Some(Range::new(self.start, value, self.count)))
        }
    }

    fn apply(&self, instruction: &Instruction) -> Range {
        match instruction {
            Instruction::Add(x, _) => Range::new(self.start + x, self.end + x, self.count),
            Instruction::Sub(x, _) => Range::new(x - self.end, x - self.start, self.count),
        }
    }

    fn is_in_range(&self, value: isize) -> bool {
        value >= self.start && value <= self.end
    }
}


pub fn part_one(input: &[String]) -> Result<usize, String> {
    let instructions = input.iter().map(|s| parse_instruction(s)).collect::<Vec<Instruction>>();
    let result = instructions.iter().fold(2026isize, |acc, instr| execute_instruction(acc, instr));
    Ok(result as usize)
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let instructions = input.iter().map(|s| parse_instruction(s)).collect::<Vec<Instruction>>();
    let max = instructions.iter().fold(2026isize, |acc, instr| acc + get_value(instr));

    let mut ranges = vec![Range::new(-max, max, 1)];
    for instruction in &instructions {
        ranges = step(&ranges, instruction);
    }

    Ok(ranges.iter().find(|range| range.is_in_range(2026)).map_or(0, |range| range.count))
}

fn step(ranges: &[Range], instruction: &Instruction) -> Vec<Range> {
    let condition = match instruction {
        Instruction::Add(_, c) | Instruction::Sub(_, c) => c,
    };

    let mut pieces = Vec::with_capacity(ranges.len() * 2);
    for range in ranges {
        let (holds, fails) = match condition {
            None => (Some(*range), None),
            Some(Condition::Less(value)) => range.split_at_less(*value),
            Some(Condition::Greater(value)) => range.split_at_greater(*value),
        };
        pieces.extend(holds.map(|h| h.apply(instruction)));
        pieces.extend(fails);
    }

    normalize(pieces)
}

fn normalize(pieces: Vec<Range>) -> Vec<Range> {
    let mut diff: BTreeMap<isize, isize> = BTreeMap::new();
    for piece in pieces {
        *diff.entry(piece.start).or_default() += piece.count as isize;
        *diff.entry(piece.end + 1).or_default() -= piece.count as isize;
    }

    let mut result = Vec::new();
    let mut running = 0isize;
    let mut prev: Option<isize> = None;
    for (&pos, &delta) in &diff {
        if let Some(start) = prev {
            if running != 0 {
                result.push(Range::new(start, pos - 1, running as usize));
            }
        }
        running += delta;
        prev = Some(pos);
    }
    result
}

fn get_value(instruction: &Instruction) -> isize {
    match instruction {
        Instruction::Add(x, _) => (*x).abs(),
        Instruction::Sub(x, _) => (*x).abs(),        
    }
}

fn parse_instruction(instruction: &str) -> Instruction {
    let parts: Vec<&str> = instruction.split(" = ").collect();
    let instruction_body = parts[1];

    let mut body_parts = instruction_body.split(" if ");

    let body = body_parts.next().unwrap();
    let condition = body_parts.next().and_then(|condition| {
        let cond_parts: Vec<&str> = condition.split_whitespace().collect();
        match cond_parts[1] {
            ">" => Some(Condition::Greater(cond_parts[2].parse::<isize>().unwrap())),
            "<" => Some(Condition::Less(cond_parts[2].parse::<isize>().unwrap())),
            _ => None,
        }         
    });

    let body_parts: Vec<&str> = body.split_whitespace().collect();            
    match body_parts[1] {
        "+" => Instruction::Add(body_parts[2].parse::<isize>().unwrap(), condition),
        "-" => Instruction::Sub(body_parts[0].parse::<isize>().unwrap(), condition),
        _ => panic!("Unknown operator"),
    }
}

fn execute_instruction(acc: isize, instruction: &Instruction) -> isize {
    match instruction {
        Instruction::Add(x, condition) => {
            if let Some(cond) = condition {
                if match cond {
                    Condition::Greater(val) => acc > *val,
                    Condition::Less(val) => acc < *val,
                } {
                    acc + x
                } else {
                    acc
                }
            } else {
                acc + x
            }
        }
        Instruction::Sub(x, condition) => {
            if let Some(cond) = condition {
                if match cond {
                    Condition::Greater(val) => acc > *val,
                    Condition::Less(val) => acc < *val,
                } {
                    x - acc
                } else {
                    acc
                }
            } else {
                x - acc
            }
        }        
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let result = part_one(&input).unwrap();
        let expected = 3545;
        assert_eq!(result, expected);
    }

        #[test]
    fn part_two_example() {
        let example = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let result = part_two(&input).unwrap();
        let expected = 40;
        assert_eq!(result, expected);
    }
}