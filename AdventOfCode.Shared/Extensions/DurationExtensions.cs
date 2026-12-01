using System;
using System.Collections.Generic;
using System.Text;

namespace AdventOfCode.Shared.Extensions
{
    public static class DurationExtensions
    {
        extension(long durationµs)
        {
            public string ToDurationString()
            {
                if (durationµs < 1_000)
                {
                    return $"{durationµs} µs";
                }
                else if (durationµs < 1_000_000)
                {
                    return $"{Math.Round(durationµs / 1_000.0, 2)} ms";
                }
                else
                {
                    return $"{Math.Round(durationµs / 1_000_000.0, 2)} s";
                }
            }
        }
    }
}
