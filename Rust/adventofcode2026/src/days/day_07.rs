use std::collections::{HashMap, HashSet};
use grid_helper::grid::Point;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Instruction {
    Direct(usize, usize),
    Relative(isize, isize, String),
    Between(String, String),
    Behind(String, String)
}

pub fn part_one(input: &[String]) -> Result<usize, String> {
    let mut instructions = parse_instructions(input);    
    let mut groups = HashMap::new();
    for node in &instructions {
        for instruction in node.1 {
            groups.entry(instruction.clone()).or_insert(HashSet::new()).insert(node.0.clone());
        }
    }

    let mut used_nodes = HashSet::new();
    let shovel_point = parse_point("SHOVEL".to_string(), &mut instructions, &groups, &mut used_nodes)
        .ok_or_else(|| "Could not resolve SHOVEL using the available formulas.".to_string())?;
    println!("{:?}", shovel_point);
    Ok(0)
}

pub fn part_two(input: &[String]) -> Result<usize, String> {
    let mut instructions = parse_instructions(input);
    let mut groups = HashMap::new();
    for node in &instructions {
        for instruction in node.1 {
            groups.entry(instruction.clone()).or_insert(HashSet::new()).insert(node.0.clone());
        }
    }

    let mut used_nodes = HashSet::new();
    let x_point = match parse_point("X".to_string(), &mut instructions, &groups, &mut used_nodes) {
        Some(point) => point,
        None => solve_equations("X", &parse_instructions(input))?,
    };
    println!("{:?}", x_point);
    Ok(0)
}

fn parse_instructions(input: &[String]) -> HashMap<String, Vec<Instruction>> {
    let mut instructions = HashMap::new();

    for line in input {
        let mut parts = line.split(" is ");
        let key = parts.next().unwrap().to_string();
        let value = parts.next().unwrap().to_string();
        if value.starts_with("at ") {
            let coords: Vec<usize> = value[3..]
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect();
            instructions.entry(key.clone()).or_insert(Vec::new()).push(Instruction::Direct(coords[0], coords[1]));
        } else if value.starts_with("between ") {
            let parts: Vec<&str> = value[8..].split(" and ").collect();
            let a = parts[0].to_string();
            let b = parts[1].to_string();
            
            if a > b {
                instructions.entry(key.clone()).or_insert(Vec::new()).push(Instruction::Between(b.clone(), a.clone()));
            } else {
                instructions.entry(key.clone()).or_insert(Vec::new()).push(Instruction::Between(a.clone(), b.clone()));
            }

            instructions.entry(a.clone()).or_insert(Vec::new()).push(Instruction::Behind(key.clone().to_string(), b.clone()));
            instructions.entry(b.clone()).or_insert(Vec::new()).push(Instruction::Behind(key.clone(), a.clone()));
        } else {
            let parts: Vec<&str> = value.split(" from ").collect();
            let values = parts[0].split(',').map(|s| s.replace("+", "").parse::<isize>().unwrap()).collect::<Vec<isize>>();

            let dx = values[0];
            let dy = values[1];
            instructions.entry(key.clone()).or_insert(Vec::new()).push(Instruction::Relative(
                dx,
                dy,
                parts[1].to_string(),
            ));
            instructions.entry(parts[1].to_string()).or_insert(Vec::new()).push(Instruction::Relative(-dx, -dy, key.clone()));

        }
    }

    instructions
}

fn parse_point(target: String, instructions: &mut HashMap<String, Vec<Instruction>>, instruction_group: &HashMap<Instruction, HashSet<String>>, used_nodes: &mut HashSet<String>) -> Option<Point> {
    let target_instructions = instructions.get(&target)?;
    for instruction in target_instructions {
        if let Instruction::Direct(x, y) = instruction {
            return Some(Point::new(*x, *y));
        }
    }

    if !used_nodes.insert(target.clone()) {
        return None;
    }

    let target_instructions = target_instructions.clone();
    let mut point= None;

    for instruction in &target_instructions {
        let other_nodes = instruction_group.get(instruction).unwrap();
        for other_node in other_nodes {
            if used_nodes.contains(other_node) {
                continue;
            }

            point = parse_point(other_node.clone(), instructions, instruction_group, used_nodes);

            if point.is_some() {
                break;
            }
        }

        if point.is_some() {
            break;
        }

        point = match instruction {
            Instruction::Direct(x, y) => Some(Point::new(*x, *y)),
            Instruction::Relative(dx, dy, from) => {
                if let Some(other) = parse_point(from.to_string(), instructions, instruction_group, used_nodes) {
                    Some(apply_relative(&other, *dx, *dy))
                } else {
                    None
                }
            }
            Instruction::Between(a, b) => {
                if let Some(pa) = parse_point(a.to_string(), instructions, instruction_group, used_nodes) {
                    if let Some(pb) = parse_point(b.to_string(), instructions, instruction_group, used_nodes) {
                        Some(between_points(&pa, &pb))
                    } else {
                        None
                    }
                } else {
                    None
                }                    
            }
            Instruction::Behind(a, b) => {
                if let Some(pa) = parse_point(a.to_string(), instructions, instruction_group, used_nodes) {
                    if let Some(pb) = parse_point(b.to_string(), instructions, instruction_group, used_nodes) {
                        Some(behind_points(&pa, &pb))
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
        };
       

        if point.is_some() {
            break;
        }
    }

    used_nodes.remove(&target);
    if let Some(point) = point {
        instructions.get_mut(&target).unwrap().insert(0, Instruction::Direct(point.x, point.y));
    }

    point
        
}    


fn solve_equations(target: &str, instructions: &HashMap<String, Vec<Instruction>>) -> Result<Point, String> {
    if !instructions.contains_key(target) {
        return Err(format!("No instructions mention point {target}."));
    }

    let mut names: Vec<&str> = instructions.keys().map(String::as_str).filter(|name| *name != target).collect();
    names.sort_unstable();
    // A pivot for the last variable contains only the requested point.
    names.push(target);
    let variables: HashMap<&str, usize> = names.iter().enumerate().map(|(index, &name)| (name, index)).collect();
    let count = names.len();
    let mut pivots: Vec<Option<Vec<i128>>> = vec![None; count];

    for name in &names {
        for instruction in &instructions[*name] {
            // Point coefficients, followed by the x and y right-hand sides.
            let mut row = vec![0i128; count + 2];
            let variable = variables[name];
            match instruction {
                Instruction::Direct(x, y) => {
                    row[variable] += 1;
                    row[count] = *x as i128;
                    row[count + 1] = *y as i128;
                }
                Instruction::Relative(dx, dy, from) => {
                    row[variable] += 1;
                    row[variables[from.as_str()]] -= 1;
                    row[count] = *dx as i128;
                    row[count + 1] = *dy as i128;
                }
                Instruction::Between(a, b) => {
                    row[variable] += 2;
                    row[variables[a.as_str()]] -= 1;
                    row[variables[b.as_str()]] -= 1;
                }
                Instruction::Behind(midpoint, other) => {
                    row[variable] += 1;
                    row[variables[midpoint.as_str()]] -= 2;
                    row[variables[other.as_str()]] += 1;
                }
            }

            while let Some(column) = row[..count].iter().position(|value| *value != 0) {
                let Some(previous) = &pivots[column] else {
                    break;
                };
                let divisor = i128::try_from(gcd(row[column].unsigned_abs(), previous[column].unsigned_abs()))
                    .map_err(|_| "Integer overflow during equation elimination.".to_string())?;
                let row_scale = previous[column] / divisor;
                let previous_scale = row[column] / divisor;

                // row * previous coefficient - previous row * current coefficient.
                for index in column..count + 2 {
                    row[index] = row[index].checked_mul(row_scale)
                        .and_then(|value| previous[index].checked_mul(previous_scale)
                            .and_then(|other| value.checked_sub(other)))
                        .ok_or_else(|| "Integer overflow during equation elimination.".to_string())?;
                }

                // Remove common factors to keep subsequent multiplications small.
                let divisor = row.iter().fold(0, |divisor, value| gcd(divisor, value.unsigned_abs()));
                if divisor > 1 {
                    let divisor = i128::try_from(divisor)
                        .map_err(|_| "Integer overflow during equation reduction.".to_string())?;
                    for value in &mut row {
                        *value /= divisor;
                    }
                }
            }

            if let Some(column) = row[..count].iter().position(|value| *value != 0) {
                pivots[column] = Some(row);
            } else if row[count] != 0 || row[count + 1] != 0 {
                return Err(format!("Conflicting instructions for point {name}."));
            }
        }
    }

    let row = pivots[count - 1].as_ref()
        .ok_or_else(|| format!("Coordinates for point {target} are not uniquely determined."))?;
    let mut coordinates = [0usize; 2];
    for axis in 0..2 {
        let numerator = row[count + axis];
        let denominator = row[count - 1];
        let value = numerator.checked_div(denominator)
            .ok_or_else(|| format!("Coordinate for point {target} exceeds the integer range."))?;
        if numerator.checked_rem(denominator) != Some(0) {
            return Err(format!("Point {target} has a non-integer coordinate."));
        }
        coordinates[axis] = usize::try_from(value)
            .map_err(|_| format!("Point {target} has a coordinate outside the usize range."))?;
    }
    Ok(Point::new(coordinates[0], coordinates[1]))
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn between_points(a: &Point, b: &Point) -> Point {
    Point::new((a.x + b.x) / 2, (a.y + b.y) / 2)
}

fn apply_relative(point: &Point, dx: isize, dy: isize) -> Point {
    Point::new((point.x as isize + dx) as usize, (point.y as isize + dy) as usize)
}

fn behind_points(a: &Point, b: &Point) -> Point {
    Point::new((2 * a.x as isize - b.x as isize) as usize, (2 * a.y as isize - b.y as isize) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_one_example() {
        let example = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let input: Vec<String> = example.lines().map(String::from).collect();
        let mut instructions = parse_instructions(&input);
        let mut groups = HashMap::new();
        for node in &instructions {
            for instruction in node.1 {
                groups.entry(instruction.clone()).or_insert(HashSet::new()).insert(node.0.clone());
            }
        }
        let mut used_nodes = HashSet::new();
        let shovel_point = parse_point("SHOVEL".to_string(), &mut instructions, &groups, &mut used_nodes);
        let expected = Point::new(10185,13797);
        assert_eq!(shovel_point, Some(expected));
    }
}