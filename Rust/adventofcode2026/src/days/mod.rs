pub mod day_01;
pub mod day_02;

pub struct Day {
    pub part_one: fn(&[String]) -> Result<i64, String>,
    pub part_two: fn(&[String]) -> Result<i64, String>,
}

pub fn get(day: u8) -> Result<Day, String> {
    match day {
        1 => Ok(Day {
            part_one: day_01::part_one,
            part_two: day_01::part_two,
        }),
        2 => Ok(Day {
            part_one: day_02::part_one,
            part_two: day_02::part_two,
        }),
        _ if (1..=12).contains(&day) => Err(format!("Day {day:02} has not been added yet.")),
        _ => Err("Enter a day number between 1 and 12.".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_unavailable_days_from_invalid_days() {
        assert_eq!(get(2).err().unwrap(), "Day 02 has not been added yet.");
        for day in [0, 26, u8::MAX] {
            assert_eq!(
                get(day).err().unwrap(),
                "Enter a day number between 1 and 12."
            );
        }
    }
}
