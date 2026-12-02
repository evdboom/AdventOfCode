using AdventOfCode.Shared.Days;
using AdventOfCode.Shared.Services;

namespace AdventOfCode2026.Days
{
    public class Day02(IFileImporter importer) : Day(importer)
    {
        private const string Nodes = "roygbv";

        public override int DayNumber => 2;

        protected override long ProcessPartOne(string[] input)
        {
            var nodes = Nodes
                .Select((c, i) => (Node: c, Index: i))
                .ToDictionary(x => x.Node, x => x.Index);

            return input[0]
                .Select(c => nodes[c])
                .Aggregate(
                    (Distance: 0L, Position: 0),
                    (acc, node) =>
                    {
                        var nextPosition = node;
                        var travelled = nextPosition - acc.Position;
                        if (travelled <= 0)
                        {
                            travelled += nodes.Count;
                        }
                        return (Distance: acc.Distance + travelled, Position: nextPosition);
                    }
                )
                .Distance;

            //var position = 0;
            //var distance = 0L;

            //foreach (var node in input[0])
            //{
            //    var nextPosition = nodes[node];
            //    var travelled = nextPosition - position;
            //    if (travelled <= 0)
            //    {
            //        travelled += nodes.Count;
            //    }
            //    distance += travelled;
            //    position = nextPosition;
            //}
            //return distance;
        }

        protected override long ProcessPartTwo(string[] input)
        {
            var nodes = Nodes
                .Select((c, i) => (Node: c, Index: i))
                .ToDictionary(x => x.Node, x => x.Index);

            return input[0]
                .Select(c => nodes[c])
                .OrderByDescending(node => node == 0 ? nodes.Count : node)
                .Aggregate(
                    (Distance: 0L, Position: 0),
                    (acc, node) =>
                    {
                        var nextPosition = node;
                        var travelled = nextPosition - acc.Position;
                        if (travelled <= 0)
                        {
                            travelled += nodes.Count;
                        }
                        return (Distance: acc.Distance + travelled, Position: nextPosition);
                    }
                )
                .Distance;

            //var position = 0;
            //var distance = 0L;

            //var ordered = input[0]
            //    .OrderByDescending(c =>
            //    {
            //        var index = nodes[c];
            //        return index == 0 ? nodes.Count : index;
            //    })
            //    .ToArray();

            //foreach (var node in ordered)
            //{
            //    var nextPosition = nodes[node];
            //    var travelled = nextPosition - position;
            //    if (travelled <= 0)
            //    {
            //        travelled += nodes.Count;
            //    }
            //    distance += travelled;
            //    position = nextPosition;
            //}
            //return distance;
        }
    }
}
