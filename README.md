# AdventOfCode
Advent of Code code

## Rust 2026

From `Rust\adventofcode2026`, run:

```powershell
cargo run
```

Enter a day number when prompted. The runner reads `inputs\day_01\input.txt`
for day 1 and prints the `i64` results of both parts. Create the input folder
and file yourself; personal inputs are ignored by Git. Paths are relative to
the Rust package, not the terminal's working directory.

Each day exposes `part_one(input: &[String]) -> i64` and
`part_two(input: &[String]) -> i64`. `Vec<String>` is the equivalent of a .NET
`string[]`; `&[String]` borrows those lines so both parts can use the same input.
The importer removes line endings (LF or CRLF), but preserves whitespace and
blank lines. A final line ending does not create an extra empty line.

### Solving a day

1. Implement the functions in
   [day_01.rs](Rust/adventofcode2026/src/days/day_01.rs). The initial `todo!()`
   calls deliberately panic until replaced.
2. In each example test, replace `example` with that part's sample text and
   `expected` with its answer, then remove that test's `#[ignore = "..."]`.
   Rust strings can span multiple lines; avoid adding indentation or an
   unintended leading newline to the sample.
3. Run `cargo test day_01` for the day's examples, or `cargo test` for all
   active tests. Unfilled example tests are ignored, not reported as passing.

### Adding a day

Copy [day_01.rs](Rust/adventofcode2026/src/days/day_01.rs) to
`src\days\day_02.rs`, update the placeholder messages, and add
`pub mod day_02;` to [days/mod.rs](Rust/adventofcode2026/src/days/mod.rs).
Register both functions in that file's `get` match before the fallback arms:

```rust
2 => Ok(Day {
    part_one: day_02::part_one,
    part_two: day_02::part_two,
}),
```

Save that day's input as `inputs\day_02\input.txt`. Unregistered days, invalid
selections, and unreadable input files produce an error and a nonzero exit code.
