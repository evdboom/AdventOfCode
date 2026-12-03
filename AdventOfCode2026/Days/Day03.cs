using System.Drawing;
using AdventOfCode.Shared.Days;
using AdventOfCode.Shared.Enums;
using AdventOfCode.Shared.Extensions;
using AdventOfCode.Shared.Grid;
using AdventOfCode.Shared.Services;

namespace AdventOfCode2026.Days;

public class Day03(IFileImporter importer) : Day(importer)
{
    public override int DayNumber => 3;

    protected override long ProcessPartOne(string[] input)
    {
        return FindSquares(input, withRotation: false);
    }

    protected override long ProcessPartTwo(string[] input)
    {
        return FindSquares(input, withRotation: true);
    }

    private static long FindSquares(string[] input, bool withRotation)
    {
        var map = input.ToGrid(c => c == '#');

        return map.Aggregate(
            0L,
            (count, cell) =>
            {
                if (!cell.Value)
                {
                    return count;
                }

                var maxRotation = withRotation
                    ? Math.Min(cell.Point.X, map.MaxY - cell.Point.Y)
                    : 0;

                var current = new Point(cell.Point.X, cell.Point.Y);
                return count + FindSquares(map, current, cell.Point, maxRotation, count);
            }
        );
    }

    private static long FindSquares(
        Grid<bool> map,
        Point current,
        Point point,
        int maxRotation,
        long count
    )
    {
        while (map.TryGetPointInDirection(current, Directions.Right, out var next))
        {
            current = next.Value;
            for (int i = 0; i <= maxRotation; i++)
            {
                if (
                    !map.TryGetCell(new(current.X, current.Y + i), out var topRight)
                    || !topRight.Value
                )
                {
                    continue;
                }

                var distance = Math.Abs(point.X - current.X);
                if (
                    map.TryGetCell(new(point.X - i, point.Y + distance), out var bottomLeft)
                    && bottomLeft.Value
                    && map.TryGetCell(
                        new(point.X + distance - i, point.Y + distance + i),
                        out var bottomRight
                    )
                    && bottomRight.Value
                )
                {
                    count++;
                }
            }
        }

        return count;
    }
}
