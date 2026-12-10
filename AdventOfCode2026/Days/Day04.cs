using AdventOfCode.Shared.Days;
using AdventOfCode.Shared.Services;

namespace AdventOfCode2026.Days;

public class Day04(IFileImporter importer) : Day(importer)
{
    public override int DayNumber => 4;

    protected override long ProcessPartOne(string[] input)
    {
        return input.Sum(FindLeast);
    }

    protected override long ProcessPartTwo(string[] input)
    {
        return FindLeast(string.Join(string.Empty, input));
    }

    private static long FindLeast(string line)
    {
        for (int i = 1; i < line.Length; i++)
        {
            var values = Enumerable.Repeat('?', i).ToArray();
            var valid = true;
            foreach (var chunk in line.Chunk(i))
            {
                foreach (var (c, index) in chunk.Select((c, index) => (c, index)))
                {
                    if (c == '?')
                    {
                        continue;
                    }

                    valid = values[index] == '?' || values[index] == c;
                    if (!valid)
                    {
                        break;
                    }

                    values[index] = c;
                }
                if (!valid)
                {
                    break;
                }
            }
            if (valid)
            {
                return i;
            }
        }

        return line.Length;
    }
}
