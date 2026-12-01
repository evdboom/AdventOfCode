mod days;
mod importer;

use std::hint::black_box;
use std::io::{self, BufRead, Write};
use std::num::NonZeroU32;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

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
    let mut reader = io::stdin().lock();
    let mut output = io::stdout().lock();
    let (day, runs) = select_run(&mut reader, &mut output)?;
    let puzzle = days::get(day)?;

    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day_{day:02}"))
        .join("input.txt");
    let input = importer::import_file(&path)
        .map_err(|error| format!("Could not read {}: {error}", path.display()))?;

    writeln!(output, "Day {day:02}")
        .map_err(|error| format!("Could not display the day: {error}"))?;

    for (part, solve) in [(1, puzzle.part_one), (2, puzzle.part_two)] {
        run_part(part, &input, runs, solve, &mut output)
            .map_err(|error| format!("Day {day:02}, part {part}: {error}"))?;
    }

    Ok(())
}

fn select_run(
    reader: &mut impl BufRead,
    output: &mut impl Write,
) -> Result<(u8, NonZeroU32), String> {
    let selection = prompt(
        reader,
        output,
        "Enter a day (1-12), or 'Loop' to repeat a day: ",
    )?;
    let looping = selection.eq_ignore_ascii_case("loop");
    let day = if looping {
        prompt(reader, output, "Enter a day to loop (1-12): ")?
    } else {
        selection
    };
    let day = day
        .parse::<u8>()
        .ok()
        .filter(|day| (1..=12).contains(day))
        .ok_or_else(|| "Enter a day number between 1 and 12.".to_string())?;
    let runs = if looping {
        prompt(reader, output, "How many runs would you like? ")?
            .parse::<NonZeroU32>()
            .map_err(|_| "Enter a positive number of runs.".to_string())?
    } else {
        NonZeroU32::MIN
    };

    Ok((day, runs))
}

fn prompt(
    reader: &mut impl BufRead,
    output: &mut impl Write,
    message: &str,
) -> Result<String, String> {
    write!(output, "{message}")
        .and_then(|_| output.flush())
        .map_err(|error| format!("Could not display the prompt: {error}"))?;
    let mut answer = String::new();
    let bytes = reader
        .read_line(&mut answer)
        .map_err(|error| format!("Could not read input: {error}"))?;
    if bytes == 0 {
        return Err("No input received.".to_string());
    }

    Ok(answer.trim().to_string())
}

fn run_part(
    part: u8,
    input: &[String],
    runs: NonZeroU32,
    mut solve: impl FnMut(&[String]) -> Result<usize, String>,
    output: &mut impl Write,
) -> Result<(), String> {
    let mut answer = 0;
    let mut timings = Vec::with_capacity(runs.get() as usize);

    for _ in 0..runs.get() {
        let start = Instant::now();
        answer = black_box(solve(black_box(input))?);
        timings.push(start.elapsed());
    }

    let total: Duration = timings.iter().sum();
    if runs.get() == 1 {
        writeln!(output, "Part {part}: {answer}, took {total:?}")
    } else {
        let min = timings.iter().min().copied().unwrap_or_default();
        let max = timings.iter().max().copied().unwrap_or_default();
        let median = median(&mut timings);
        writeln!(
            output,
            "Part {part}: {answer}, average {:?}, median {median:?} over {runs} runs (min {min:?}, max {max:?})",
            total / runs.get()
        )
    }
    .map_err(|error| format!("Could not display the result: {error}"))?;

    Ok(())
}

/// Reorders `timings` in place. With an even count, averages the two middle values.
fn median(timings: &mut [Duration]) -> Duration {
    if timings.is_empty() {
        return Duration::ZERO;
    }
    let len = timings.len();
    let middle = len / 2;
    let (lower, upper_middle, _) = timings.select_nth_unstable(middle);
    let upper_middle = *upper_middle;
    if len % 2 == 1 {
        upper_middle
    } else {
        // After selection, everything left of `middle` is <= it, so the lower middle is their max.
        let lower_middle = lower.iter().max().copied().unwrap_or(upper_middle);
        (lower_middle + upper_middle) / 2
    }
}

#[cfg(test)]
mod runner_tests {
    use super::*;

    #[test]
    fn median_ignores_outliers_and_averages_even_counts() {
        let micros = |values: &[u64]| -> Vec<Duration> {
            values.iter().map(|&v| Duration::from_micros(v)).collect()
        };
        assert_eq!(
            median(&mut micros(&[30, 600, 31, 29, 32])),
            Duration::from_micros(31)
        );
        assert_eq!(
            median(&mut micros(&[40, 30, 500, 20])),
            Duration::from_micros(35)
        );
        assert_eq!(median(&mut micros(&[7])), Duration::from_micros(7));
        assert_eq!(median(&mut []), Duration::ZERO);
    }

    #[test]
    fn selects_single_runs_and_case_insensitive_loops() {
        for (selection, expected_day, expected_runs) in [
            ("1\n", 1, 1),
            ("Loop\n1\n100\n", 1, 100),
            (" lOoP \r\n 2 \r\n 1 \r\n", 2, 1),
        ] {
            let (day, runs) = select_run(&mut selection.as_bytes(), &mut Vec::new()).unwrap();
            assert_eq!((day, runs.get()), (expected_day, expected_runs));
        }
    }

    #[test]
    fn rejects_invalid_days_and_run_counts() {
        for selection in ["0\n", "13\n", "day\n", "Loop\n0\n"] {
            assert_eq!(
                select_run(&mut selection.as_bytes(), &mut Vec::new()),
                Err("Enter a day number between 1 and 12.".to_string())
            );
        }
        for runs in ["0", "-1", "abc", "4294967296"] {
            let selection = format!("Loop\n1\n{runs}\n");
            assert_eq!(
                select_run(&mut selection.as_bytes(), &mut Vec::new()),
                Err("Enter a positive number of runs.".to_string())
            );
        }
    }

    #[test]
    fn reports_eof_at_each_prompt() {
        for selection in ["", "Loop\n", "Loop\n1\n"] {
            assert_eq!(
                select_run(&mut selection.as_bytes(), &mut Vec::new()),
                Err("No input received.".to_string())
            );
        }
    }

    #[test]
    fn runs_each_part_the_requested_number_of_times_and_reports_the_last_answer() {
        let input = vec!["example".to_string()];
        for part in [1, 2] {
            let mut calls = 0;
            let mut output = Vec::new();
            run_part(
                part,
                &input,
                NonZeroU32::new(100).unwrap(),
                |received| {
                    assert_eq!(received, input);
                    calls += 1;
                    Ok(calls)
                },
                &mut output,
            )
            .unwrap();

            assert_eq!(calls, 100);
            let output = String::from_utf8(output).unwrap();
            assert!(output.starts_with(&format!("Part {part}: 100, average ")));
            assert!(output.contains(", median "));
            assert!(output.contains(" over 100 runs (min "));
            assert!(output.contains(", max "));
        }
    }

    #[test]
    fn preserves_single_run_output() {
        let mut calls = 0;
        let mut output = Vec::new();
        run_part(
            1,
            &[],
            NonZeroU32::MIN,
            |_| {
                calls += 1;
                Ok(42)
            },
            &mut output,
        )
        .unwrap();

        assert_eq!(calls, 1);
        assert!(
            String::from_utf8(output)
                .unwrap()
                .starts_with("Part 1: 42, took ")
        );
    }

    #[test]
    fn stops_and_reports_solver_errors_without_printing_a_success_summary() {
        let mut calls = 0;
        let mut output = Vec::new();
        let result = run_part(
            2,
            &[],
            NonZeroU32::new(100).unwrap(),
            |_| {
                calls += 1;
                if calls == 3 {
                    Err("Cannot solve this input.".to_string())
                } else {
                    Ok(42)
                }
            },
            &mut output,
        );

        assert_eq!(result, Err("Cannot solve this input.".to_string()));
        assert_eq!(calls, 3);
        assert!(output.is_empty());
    }
}
