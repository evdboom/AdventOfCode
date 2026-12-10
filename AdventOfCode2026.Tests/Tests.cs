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

        public class Day02Tests01() : TestDay<Day02, TestData>("1_1", "2_1")
        {
            protected override long ExpectedResultPartOne => 16;
            protected override long ExpectedResultPartTwo => 32;
        }

        public class Day02Tests02() : TestDay<Day02, TestData>("1_2", "2_2")
        {
            protected override long ExpectedResultPartOne => 11;
            protected override long ExpectedResultPartTwo => 33;
        }

        public class Day02Tests03() : TestDay<Day02, TestData>("1_3", "2_3")
        {
            protected override long ExpectedResultPartOne => 30;
            protected override long ExpectedResultPartTwo => 55;
        }

        public class Day02Tests04() : TestDay<Day02, TestData>("1_4", "2_4")
        {
            protected override long ExpectedResultPartOne => 35;
            protected override long ExpectedResultPartTwo => 103;
        }

        public class Day03Tests01() : TestDay<Day03, TestData>("1_1", "2_1")
        {
            protected override long ExpectedResultPartOne => 1;
            protected override long ExpectedResultPartTwo => 5;
        }

        public class Day03Tests02() : TestDay<Day03, TestData>("1_2", "2_2")
        {
            protected override long ExpectedResultPartOne => 2;
            protected override long ExpectedResultPartTwo => 196;
        }

        public class Day04Tests : TestDay<Day04, TestData>
        {
            protected override long ExpectedResultPartOne => 16;
            protected override long ExpectedResultPartTwo => 16;
        }
    }
}
