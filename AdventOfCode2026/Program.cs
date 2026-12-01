using AdventOfCode.Generated;
using AdventOfCode.Shared.Services;
using AdventOfCode2026.Days;

var runner = Runner.CreateRunner(services =>
    GeneratedDays.Register(services, typeof(Day01).Namespace)
);

Console.WriteLine("Hello, Santa!");
await runner.Run();
Console.WriteLine("Press any key to close");
Console.ReadKey();
