using AdventOfCode.Shared.Days;
using AdventOfCode.Shared.Services;

namespace AdventOfCode2026.Days;

public class Day01(IFileImporter importer) : Day(importer)
{
    public override int DayNumber => 1;

    protected override long ProcessPartOne(string[] input)
    {
        return input
            .Select(long.Parse)
            .GroupBy(x => x)
            .Select(kvp => (Id: kvp.Key, Count: kvp.Count()))
            .OrderByDescending(x => x.Count)
            .Take(3)
            .Aggregate(1L, (product, x) => product * x.Id);
    }

    protected override long ProcessPartTwo(string[] input)
    {
        return input
            .Select(long.Parse)
            .GroupBy(x => x)
            .Select(kvp => (Id: kvp.Key, Count: kvp.Count()))
            .OrderBy(x => x.Count)
            .Take(3)
            .Aggregate(1L, (product, x) => product * x.Id);
    }
}
