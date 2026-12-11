pub mod day_01;
pub mod day_02;
pub mod day_03;
pub mod day_04;
pub mod day_05;
pub mod day_06;
pub mod day_07;
pub mod day_08;
pub mod day_09;
pub mod day_10;
pub mod day_11;

pub struct Day {
    pub part_one: fn(&[String]) -> Result<usize, String>,
    pub part_two: fn(&[String]) -> Result<usize, String>,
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
        3 => Ok(Day {
            part_one: day_03::part_one,
            part_two: day_03::part_two,
        }),
        4 => Ok(Day {
            part_one: day_04::part_one,
            part_two: day_04::part_two,
        }),
        5 => Ok(Day {
            part_one: day_05::part_one,
            part_two: day_05::part_two,
        }),       
        6 => Ok(Day {
            part_one: day_06::part_one,
            part_two: day_06::part_two,
        }),
        7 => Ok(Day {
            part_one: day_07::part_one,
            part_two: day_07::part_two,
        }),
        8 => Ok(Day {
            part_one: day_08::part_one,
            part_two: day_08::part_two,
        }),
        9 => Ok(Day {
            part_one: day_09::part_one,
            part_two: day_09::part_two,
        }),
        10 => Ok(Day {
            part_one: day_10::part_one,
            part_two: day_10::part_two,
        }),
        11 => Ok(Day {
            part_one: day_11::part_one,
            part_two: day_11::part_two,
        }),
        _ if (1..=12).contains(&day) => Err(format!("Day {day:02} has not been added yet.")),
        _ => Err("Enter a day number between 1 and 12.".to_string()),
    }
}
