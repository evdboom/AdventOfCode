using AdventOfCode.Shared.Days;
using AdventOfCode.Shared.Services;

namespace AdventOfCode2026.Days;

public class Day05(IFileImporter importer) : Day(importer)
{
    public override int DayNumber => 5;

    protected override long ProcessPartOne(string[] input)
    {
        var operations = GetOperations(input[0]);
        return PressButtonsNumberOfTimes(operations, maxPresses: 3);
    }

    protected override long ProcessPartTwo(string[] input)
    {
        var operations = GetOperations(input[0]);
        return PressButtonsTillMax(operations, maxValue: 9999);
    }

    private static long PressButtonsNumberOfTimes(List<Func<long, long>> operations, int maxPresses)
    {
        long value = 0;
        var seen = new HashSet<long>();
        var queue = new Queue<(long value, int presses)>();
        seen.Add(0);
        queue.Enqueue((value, 0));

        while (queue.TryDequeue(out var current))
        {
            if (current.presses >= maxPresses)
            {
                continue;
            }
            foreach (var operation in operations)
            {
                var newValue = operation(current.value);
                if (seen.Add(newValue))
                {                    
                    queue.Enqueue((newValue, current.presses + 1));
                }
            }
        }

        return seen.Sum();
    }

    private static long PressButtonsTillMax(List<Func<long, long>> operations, long maxValue)
    {
        long value = 0;
        var seen = new HashSet<long>();
        var queue = new Queue<long>();
        seen.Add(0);
        queue.Enqueue(value);

        while (queue.TryDequeue(out var current))
        {
            foreach (var operation in operations)
            {
                var newValue = operation(current);               
                if (newValue <= maxValue && seen.Add(newValue))
                {
                    queue.Enqueue(newValue);
                }
            }
        }

        return seen.Sum();
    }

    private static List<Func<long, long>> GetOperations(string line)
    {
        return line
            .Split(" ")
            .Select(GetOperation)
            .ToList();      
    }

    private static Func<long, long> GetOperation(string operation)
    {
        if (operation == "[bksp]")
        {
            return Backspace;
        }
        else if (operation == "[oct]")
        {
            return Octal;
        }

        var core = operation.Trim('[', ']');
        if (core[0] == '/')
        {
            return value => Divide(value, long.Parse(core[1..]));
        }
        else if (core[0] == '*')
        {
            return value => Multiply(value, long.Parse(core[1..]));
        }
        else if (core.Contains("->"))
        {
            var parts = core.Split("->");
            return value => Replace(value, parts[0][0], parts[1][0]);

        }
        else
        {
            return value => Append(value, long.Parse(core));
        }
    }

    private static long Append(long value, long append)
    {
        return value * 10 + append;
    }

    private static long Multiply(long value, long multiply)
    {
        return value * multiply;
    }

    private static long Divide(long value, long divide)
    {
        return value / divide;
    }

    private static long Replace(long value, char from, char to)
    {
        return long.Parse($"{value}".Replace(from, to));
    }

    private static long Octal(long value)
    {
        return long.Parse(Convert.ToString(value, 8));
    }

    private static long Backspace(long value)
    {        
        return value < 10
            ? 0
            : long.Parse($"{value}"[..^1]);
    }
}
