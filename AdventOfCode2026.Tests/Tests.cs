using AdventOfCode.Shared.Testing;
using AdventOfCode2026.Days;

namespace AdventOfCode2026.Tests
{
    public class Tests
    {
        public class Day01Tests : TestDay<Day01, TestData>
        {
            protected override long ExpectedResultPartOne => 186276;
            protected override long ExpectedResultPartTwo => 193050;
        }
    }
}
