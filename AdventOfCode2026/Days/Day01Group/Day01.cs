using AdventOfCode.Shared.Days;
using AdventOfCode.Shared.Services;

namespace AdventOfCode2026.Days;

public class Day01(IFileImporter importer) : Day(importer)
{
    public override int DayNumber => 1;

    protected override long ProcessPartOne(string[] input)
    {
        var values = Enumerable.Repeat(0, 1000).ToArray();
        foreach (var line in input)
        {
            var id = int.Parse(line);
            values[id]++;
        }

        var queue = new PriorityQueue<int, int>(
            values.Select((value, index) => (Id: index, Count: -value)).Where(x => x.Count < 0)
        );

        var result = 1L;
        for (int i = 0; i < 3; i++)
        {
            queue.TryDequeue(out var id, out _);
            result *= id;
        }

        return result;

        //return input
        //    .GroupBy(x => x)
        //    .Select(kvp => (Id: long.Parse(kvp.Key), Count: kvp.Count()))
        //    .OrderByDescending(x => x.Count)
        //    .Take(3)
        //    .Aggregate(1L, (product, x) => product * x.Id);
    }

    protected override long ProcessPartTwo(string[] input)
    {
        var values = Enumerable.Repeat(0, 1000).ToArray();
        foreach (var line in input)
        {
            var id = int.Parse(line);
            values[id]++;
        }

        var queue = new PriorityQueue<int, int>(
            values.Select((value, index) => (Id: index, Count: value)).Where(x => x.Count > 0)
        );

        var result = 1L;
        for (int i = 0; i < 3; i++)
        {
            queue.TryDequeue(out var id, out _);
            result *= id;
        }

        return result;

        //return input
        //    .GroupBy(x => x)
        //    .Select(kvp => (Id: long.Parse(kvp.Key), Count: kvp.Count()))
        //    .OrderBy(x => x.Count)
        //    .Take(3)
        //    .Aggregate(1L, (product, x) => product * x.Id);
    }
}
