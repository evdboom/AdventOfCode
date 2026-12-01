mod days;
mod importer;

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::Instant;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    print!("Enter a day (1-12): ");
    io::stdout()
        .flush()
        .map_err(|error| format!("Could not display the prompt: {error}"))?;

    let mut answer = String::new();
    io::stdin()
        .read_line(&mut answer)
        .map_err(|error| format!("Could not read the day: {error}"))?;
    let day: u8 = answer
        .trim()
        .parse()
        .map_err(|_| "Enter a day number between 1 and 12.".to_string())?;
    let puzzle = days::get(day)?;

    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day_{day:02}"))
        .join("input.txt");
    let input = importer::import_file(&path)
        .map_err(|error| format!("Could not read {}: {error}", path.display()))?;

    println!("Day {day:02}");

    let start = Instant::now();
    let part_one = (puzzle.part_one)(&input);
    let duration_one = start.elapsed();
    let part_two = (puzzle.part_two)(&input);
    let duration_two = start.elapsed() - duration_one;

    if let Ok(part_one) = part_one {
        println!("Part 1: {}, took {:?}", part_one, duration_one);
    }
    
    if let Ok(part_two) = part_two {
        println!("Part 2: {}, took {:?}", part_two, duration_two);
    }
    
    Ok(())
}
