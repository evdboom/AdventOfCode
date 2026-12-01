# AdventOfCode
Advent of Code code

## .NET runner and Native AOT

Each year's executable references `AdventOfCode.Generators` as an analyzer.
At build time, its incremental source generator finds concrete `IDay`
implementations in that project and emits `GeneratedDays.Register` with
explicit singleton constructor factories. `Runner.CreateRunner` accepts a
registration callback instead of scanning the entry assembly with reflection.
The namespace passed by `Program.cs` is matched exactly; subnamespaces are not
included. Registrations are sorted by fully qualified type name.

To add a day, add a concrete `Day` subclass in the year's `Days` namespace with
one public constructor taking registered services (currently `IFileImporter`
and optionally `IScreenWriter`). No registration list, attributes, or partial
declarations are needed. Generic, inaccessible, or file-local day classes
produce `AOCGEN001`; unsupported constructors produce `AOCGEN002`. Constructor
parameters must be reference-type services passed by value. Additional service
dependencies must also be registered in the callback or shared runner setup.

All year executables enable Native AOT publishing. For example:

```powershell
dotnet publish .\AdventOfCode2026\AdventOfCode2026.csproj -c Release -r win-x64
```

On Windows, install Visual Studio's **Desktop development with C++** workload
and a Windows SDK for native linking. Run the published executable from a
directory containing `Inputs\Input01.txt` (and the other days' inputs).
Review trim/AOT warnings when introducing new dependencies or puzzle code.

To inspect generated code, expand the generator under the year project's
Dependencies > Analyzers in Visual Studio, or build with
`-p:EmitCompilerGeneratedFiles=true` and look under `obj\Debug\net11.0\generated`.
Generator regression tests live in
`AdventOfCode2026.Tests\DayRegistrationGeneratorTests.cs`.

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
