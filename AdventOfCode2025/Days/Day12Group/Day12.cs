using AdventOfCode.Shared.Days;
using AdventOfCode.Shared.Extensions;
using AdventOfCode.Shared.Grid;
using AdventOfCode.Shared.Services;
using AdventOfCode2025.Days.Day12Group;

namespace AdventOfCode2025.Days;

public class Day12(IFileImporter fileImporter) : Day(fileImporter)
{
    public override int DayNumber => 12;

    protected override long ProcessPartOne(string[] input)
    {
        var (shapes, areas) = ParseInput(input);

        var valid = new List<Area>();

        foreach (var area in areas)
        {
            var totalSurface = (long)(area.Width * area.Height);
            var totalRequiredPackages = shapes
                .Select(
                    (shape, index) =>
                    {
                        var shapeSurface = shape.Count(c => c.Value);
                        return (long)(shapeSurface * area.RequiredPackages[index]);
                    }
                )
                .Sum();

            if (totalSurface >= totalRequiredPackages)
            {
                valid.Add(area);
            }
        }
        return valid.Count;
    }

    protected override long ProcessPartTwo(string[] input)
    {
        throw new NotImplementedException();
    }

    private (List<Grid<bool>> Shapes, List<Area> Areas) ParseInput(string[] input)
    {
        var shapes = new List<Grid<bool>>();
        var areas = new List<Area>();
        bool areasStarted = false;
        List<string> currentShape = [];
        foreach (var line in input)
        {
            if (string.IsNullOrWhiteSpace(line))
            {
                if (currentShape.Count > 0)
                {
                    shapes.Add(currentShape.ToArray().ToGrid(c => c == '#'));
                    currentShape.Clear();
                }
                continue;
            }

            areasStarted = areasStarted || line.Contains('x');

            if (!areasStarted)
            {
                if (line.Contains(':'))
                {
                    continue;
                }

                currentShape.Add(line);
                continue;
            }

            var parts = line.Split(':', StringSplitOptions.RemoveEmptyEntries);
            var dimensions = parts[0]
                .Split('x', StringSplitOptions.RemoveEmptyEntries)
                .Select(int.Parse)
                .ToArray();
            var requiredPackages = parts[1]
                .Split(' ', StringSplitOptions.RemoveEmptyEntries)
                .Select(int.Parse)
                .ToArray();

            areas.Add(
                new Area
                {
                    Width = dimensions[0],
                    Height = dimensions[1],
                    RequiredPackages = requiredPackages,
                }
            );
        }
        return (shapes, areas);
    }
}
