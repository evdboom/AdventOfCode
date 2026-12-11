using AdventOfCode.Shared.Days;
using AdventOfCode.Shared.Extensions;
using AdventOfCode.Shared.Grid;
using AdventOfCode.Shared.Services;
using System.Diagnostics.CodeAnalysis;
using System.Drawing;

namespace AdventOfCode2026.Days;

public class Day06(IFileImporter importer, IScreenWriter writer) : Day(importer)
{
    public override int DayNumber => 6;

    protected override long ProcessPartOne(string[] input)
    {
        var relations = MapRelations(input);
        var grid = MapToGrid(relations, partOne: true).First();

        return grid.GetCell(new Point(grid.Width / 2, grid.Width / 2)).Value!.Value;
    }

    protected override long ProcessPartTwo(string[] input)
    {
        var relations = MapRelations(input);
        MapToGrid(relations, partOne: false).ToList();

        return 0;
    }

    private static Dictionary<int, List<int>> MapRelations(string[] input)
    {
        var relations = new Dictionary<int, HashSet<int>>();
        foreach (var line in input)
        {
            var parts = line.Split('-');
            var source = int.Parse(parts[0]);
            var targets = parts[1].Split(',').Select(int.Parse);

            relations.TryAdd(source, []);
            foreach (var target in targets)
            {
                relations.TryAdd(target, []);

                relations[source].Add(target);
                relations[target].Add(source);
            }
        }
        return relations.ToDictionary(kvp => kvp.Key, kvp => kvp.Value.ToList());
    }

    private IEnumerable<Grid<int?>> MapToGrid(Dictionary<int, List<int>> relations, bool partOne)
    {
        var size = (int)Math.Sqrt(relations.Count);
        foreach (var corner in relations.Where(r => r.Value.Count == 2).Select(r => r.Key))
        {
            var added = new Dictionary<int, Point>();
            var grid = new Grid<int?>(size, size);

            grid[0, 0] = corner;
            added[corner] = new Point(0, 0);

            // start richting
            var down = relations[corner][0];
            grid[0, 1] = down;
            added[down] = new Point(0, 1);
            var right = relations[corner][1];
            grid[1, 0] = right;
            added[right] = new Point(1, 0);

            var queue = new Queue<int>();
            foreach (var option in relations.Keys.Where(r => !added.ContainsKey(r)))
            {
                queue.Enqueue(option);
            }

            while (queue.TryDequeue(out var current))
            {
                if (TryProcessQueue(relations, added, grid, current, out var candidate))
                {
                    grid[candidate.Value] = current;
                    added[current] = candidate.Value;
                }
                else
                {
                    queue.Enqueue(current);
                }
            }

            if (!partOne && FoundPoint(added))
            {
                yield break;
            }

            yield return grid;
            if (partOne)
            {
                yield break;
            }
        }
    }


    private bool FoundPoint(Dictionary<int, Point> added)
    {
        var point1 = added[1];
        var point2 = added[2];
        var point3 = added[3];

        if (point1.X - point2.X == 18 &&
            point3.X - point1.X == 9 &&
            point2.Y - point1.Y == 29 &&
            point3.Y - point1.Y == 5)
        {
            var deltaX = 47 - point1.X;
            var deltaY = 30 - point1.Y;

            var wanted = added[2026];

            writer.WriteLine($"Found 2026 at {wanted.X + deltaX}, {wanted.Y + deltaY}");
            return true;
        }

        return false;
    }

    private bool TryProcessQueue(Dictionary<int, List<int>> relations, Dictionary<int, Point> added, Grid<int?> grid, int current, [NotNullWhen(true)] out Point? candidate)
    {
        var neighbors = relations[current];
        var knownNeighbors = neighbors.Where(added.ContainsKey).Select(added.GetValueOrDefault).ToList();
        if (knownNeighbors.Count == 0 || neighbors.Count - knownNeighbors.Count > 2)
        {
            candidate = null;
            return false;
        }

        var candidates = knownNeighbors.Aggregate(new List<Point>(), (acc, test) =>
        {
            var targets = grid.Adjacent(test, compare => !compare.Target.HasValue);

            return acc.Count == 0
                ? targets.ToList()
                : acc.Intersect(targets).ToList();
        });

        if (candidates.Count > 1)
        {
            candidate = null;
            return false;
        }

        candidate = candidates[0];
        return true;
    }
}
