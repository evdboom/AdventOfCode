using System.Diagnostics.CodeAnalysis;
using System.Drawing;
using AdventOfCode.Shared.Enums;
using AdventOfCode.Shared.Grid;
using AdventOfCode.Shared.Services;

namespace AdventOfCode.Shared.Extensions
{
    public static class GridExtensions
    {
        extension(string[] input)
        {
            public Grid<int> ToIntGrid()
            {
                return input.ToGrid((c) => int.Parse($"{c}"));
            }

            public Grid<T> ToGrid<T>(
                Func<char, T> parse,
                Func<char, bool> findStart,
                out Point? start
            )
            {
                var grid = new Grid<T>(input[0].Length, input.Length);
                start = null;
                foreach (var point in grid.Select(cell => cell.Point))
                {
                    var value = input[point.Y][point.X];
                    grid[point] = parse(value);
                    if (findStart(value))
                    {
                        start = point;
                    }
                }
                return grid;
            }

            public Grid<char> ToGrid()
            {
                return input.ToGrid(c => c);
            }

            public Grid<T> ToGrid<T>(Func<char, T> parse)
            {
                return input.ToGrid(parse, _ => false, out _);
            }
        }

        extension(Point point)
        {
            public Point GetAdjacentInDirection(Directions direction)
            {
                return direction switch
                {
                    Directions.Up => point with { Y = point.Y - 1 },
                    Directions.Down => point with { Y = point.Y + 1 },
                    Directions.Left => point with { X = point.X - 1 },
                    Directions.Right => point with { X = point.X + 1 },
                    Directions.UpLeft => point with { X = point.X - 1, Y = point.Y - 1 },
                    Directions.UpRight => point with { X = point.X + 1, Y = point.Y - 1 },
                    Directions.DownLeft => point with { X = point.X - 1, Y = point.Y + 1 },
                    Directions.DownRight => point with { X = point.X + 1, Y = point.Y + 1 },
                    _ => throw new ArgumentException("Invalid Direction", nameof(direction)),
                };
            }

            public IEnumerable<Point> Adjacent(bool allowDiagonal = false)
            {
                yield return point with
                {
                    X = point.X + 1,
                };
                yield return point with
                {
                    X = point.X - 1,
                };
                yield return point with
                {
                    Y = point.Y + 1,
                };
                yield return point with
                {
                    Y = point.Y - 1,
                };

                if (allowDiagonal)
                {
                    yield return point with
                    {
                        X = point.X + 1,
                        Y = point.Y + 1,
                    };
                    yield return point with
                    {
                        X = point.X - 1,
                        Y = point.Y + 1,
                    };
                    yield return point with
                    {
                        X = point.X + 1,
                        Y = point.Y - 1,
                    };
                    yield return point with
                    {
                        X = point.X - 1,
                        Y = point.Y - 1,
                    };
                }
            }
        }

        extension<T>(Grid<T> grid)
        {
            public void Replace(Func<GridCell<T>, T> replace)
            {
                foreach (var cell in grid)
                {
                    grid[cell.Point] = replace(cell);
                }
            }

            public bool TryGetPointInDirection(
                Point point,
                Directions direction,
                [NotNullWhen(true)] out Point? target
            )
            {
                return TryGetPointInDirection(grid, point, direction, _ => true, out target);
            }

            public bool TryGetPointInDirection(
                Point point,
                Directions direction,
                Func<(T Origin, T Target), bool> compare,
                [NotNullWhen(true)] out Point? target
            )
            {
                return TryGetPointInDirection(
                    grid,
                    point.X,
                    point.Y,
                    direction,
                    compare,
                    out target
                );
            }

            public bool TryGetPointInDirection(
                int x,
                int y,
                Directions direction,
                [NotNullWhen(true)] out Point? target
            )
            {
                return TryGetPointInDirection(grid, x, y, direction, _ => true, out target);
            }

            public bool TryGetPointInDirection(
                int x,
                int y,
                Directions direction,
                Func<(T Origin, T Target), bool> compare,
                [NotNullWhen(true)] out Point? target
            )
            {
                target = direction switch
                {
                    Directions.Up => new Point(x, y - 1),
                    Directions.Down => new Point(x, y + 1),
                    Directions.Left => new Point(x - 1, y),
                    Directions.Right => new Point(x + 1, y),
                    Directions.UpLeft => new Point(x - 1, y - 1),
                    Directions.UpRight => new Point(x + 1, y - 1),
                    Directions.DownLeft => new Point(x - 1, y + 1),
                    Directions.DownRight => new Point(x + 1, y + 1),
                    _ => throw new ArgumentException("Invalid Direction", nameof(direction)),
                };
                var valid =
                    target.Value.X >= 0
                    && target.Value.X <= grid.MaxX
                    && target.Value.Y >= 0
                    && target.Value.Y <= grid.MaxY
                    && compare((grid[x, y], grid[target.Value]));

                if (!valid)
                {
                    target = null;
                }

                return valid;
            }

            public IEnumerable<(Point Point, Directions Direction, T Value)> AdjacentWithDirection(
                Point point,
                bool allowDiagonal = false
            )
            {
                return AdjacentWithDirection(grid, point.X, point.Y, allowDiagonal);
            }

            public IEnumerable<(Point Point, Directions Direction, T Value)> AdjacentWithDirection(
                int x,
                int y,
                bool allowDiagonal = false
            )
            {
                return AdjacentWithDirection(grid, x, y, _ => true, allowDiagonal);
            }

            public IEnumerable<(Point Point, Directions Direction, T Value)> AdjacentWithDirection(
                Point point,
                Func<(T Origin, T Target), bool> compare,
                bool allowDiagonal = false
            )
            {
                return AdjacentWithDirection(grid, point.X, point.Y, compare, allowDiagonal);
            }

            public IEnumerable<(Point Point, Directions Direction, T Value)> AdjacentWithDirection(
                int x,
                int y,
                Func<(T Origin, T Target), bool> compare,
                bool allowDiagonal = false
            )
            {
                return allowDiagonal
                    ? AdjacentWithDirection(grid, x, y, compare, Directions.All)
                    : AdjacentWithDirection(grid, x, y, compare, Directions.Cardinal);
            }

            public IEnumerable<(Point Point, Directions Direction, T Value)> AdjacentWithDirection(
                Point point,
                Func<(T Origin, T Target), bool> compare,
                Directions directions
            )
            {
                return AdjacentWithDirection(grid, point.X, point.Y, compare, directions);
            }

            public IEnumerable<(Point Point, Directions Direction, T Value)> AdjacentWithDirection(
                int x,
                int y,
                Func<(T Origin, T Target), bool> compare,
                Directions directions
            )
            {
                if ((directions & Directions.Up) > 0 && y > 0)
                {
                    var point = new Point(x, y - 1);
                    var value = grid[point];
                    if (compare((grid[x, y], value)))
                    {
                        yield return (point, Directions.Up, value);
                    }
                }
                if ((directions & Directions.Down) > 0 && y < grid.MaxY)
                {
                    var point = new Point(x, y + 1);
                    var value = grid[point];
                    if (compare((grid[x, y], value)))
                    {
                        yield return (point, Directions.Down, value);
                    }
                }
                if ((directions & Directions.Left) > 0 && x > 0)
                {
                    var point = new Point(x - 1, y);
                    var value = grid[point];
                    if (compare((grid[x, y], value)))
                    {
                        yield return (point, Directions.Left, value);
                    }
                }
                if ((directions & Directions.Right) > 0 && x < grid.MaxX)
                {
                    var point = new Point(x + 1, y);
                    var value = grid[point];
                    if (compare((grid[x, y], value)))
                    {
                        yield return (point, Directions.Right, value);
                    }
                }
                if ((directions & Directions.UpLeft) > 0 && x > 0 && y > 0)
                {
                    var point = new Point(x - 1, y - 1);
                    var value = grid[point];
                    if (compare((grid[x, y], value)))
                    {
                        yield return (point, Directions.UpLeft, value);
                    }
                }
                if ((directions & Directions.DownLeft) > 0 && x > 0 && y < grid.MaxY)
                {
                    var point = new Point(x - 1, y + 1);
                    var value = grid[point];
                    if (compare((grid[x, y], value)))
                    {
                        yield return (point, Directions.DownLeft, value);
                    }
                }
                if ((directions & Directions.UpRight) > 0 && x < grid.MaxX && y > 0)
                {
                    var point = new Point(x + 1, y - 1);
                    var value = grid[point];
                    if (compare((grid[x, y], value)))
                    {
                        yield return (point, Directions.UpRight, value);
                    }
                }
                if ((directions & Directions.DownRight) > 0 && x < grid.MaxX && y < grid.MaxY)
                {
                    var point = new Point(x + 1, y + 1);
                    var value = grid[point];
                    if (compare((grid[x, y], value)))
                    {
                        yield return (point, Directions.DownRight, value);
                    }
                }
            }

            public IEnumerable<GridCell<T>> AdjacentCells(
                GridCell<T> cell,
                Func<(GridCell<T> Origin, GridCell<T> Target), bool> compare,
                bool allowDiagonal = false
            )
            {
                return AdjacentWithDirection(grid, cell.Point, allowDiagonal)
                    .Select(adjacent => new GridCell<T>(adjacent.Point, adjacent.Value))
                    .Where(adjacent => compare((cell, adjacent)));
            }

            public IEnumerable<Point> Adjacent(
                Point point,
                Func<(T Origin, T Target), bool> compare,
                bool allowDiagonal = false
            )
            {
                return Adjacent(grid, point.X, point.Y, compare, allowDiagonal);
            }

            public IEnumerable<Point> Adjacent(Point point, bool allowDiagonal = false)
            {
                return Adjacent(grid, point.X, point.Y, allowDiagonal);
            }

            public IEnumerable<Point> Adjacent(int x, int y, bool allowDiagonal = false)
            {
                return AdjacentWithDirection(grid, x, y, _ => true, allowDiagonal)
                    .Select(adjecent => adjecent.Point);
            }

            public IEnumerable<Point> Adjacent(
                int x,
                int y,
                Func<(T Origin, T Target), bool> compare,
                bool allowDiagonal = false
            )
            {
                return AdjacentWithDirection(grid, x, y, compare, allowDiagonal)
                    .Select(adjecent => adjecent.Point);
            }

            public void PrintGrid(IScreenWriter screenWriter, Func<T, char> writeFunction)
            {
                for (int j = 0; j < grid.Height; j++)
                {
                    for (int i = 0; i < grid.Width; i++)
                    {
                        screenWriter.Write(writeFunction(grid[i, j]));
                    }
                    screenWriter.NewLine();
                }
            }
        }

        public static IEnumerable<Point> Adjacent(
            this Grid<int> grid,
            int x,
            int y,
            int compare,
            bool allowDiagonal = false
        )
        {
            return Adjacent(grid, x, y, (adjecent) => adjecent.Target <= compare, allowDiagonal);
        }

        public static void PrintGrid(this Grid<int> grid, IScreenWriter screenWriter)
        {
            for (int j = 0; j < grid.Height; j++)
            {
                for (int i = 0; i < grid.Width; i++)
                {
                    screenWriter.Write(grid[i, j]);
                }
                screenWriter.NewLine();
            }
        }

        public static void PrintGrid(this Grid<bool> grid, IScreenWriter screenWriter)
        {
            grid.PrintGrid(screenWriter, c => c ? 'T' : 'F');
        }

        public static void PrintGrid(this Grid<char> grid, IScreenWriter screenWriter)
        {
            grid.PrintGrid(screenWriter, c => c);
        }
    }
}
