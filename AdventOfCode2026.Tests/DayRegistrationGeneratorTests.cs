using System.Collections.Immutable;
using System.Reflection;
using AdventOfCode.Generators;
using AdventOfCode.Shared.Days;
using AdventOfCode.Shared.Services;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.Extensions.DependencyInjection;

namespace AdventOfCode2026.Tests;

public class DayRegistrationGeneratorTests
{
    private static readonly ImmutableArray<MetadataReference> References =
        ((string)AppContext.GetData("TRUSTED_PLATFORM_ASSEMBLIES")!).Split(Path.PathSeparator)
        .Concat([
            typeof(IDay).Assembly.Location,
            typeof(IServiceCollection).Assembly.Location,
            typeof(ServiceCollectionContainerBuilderExtensions).Assembly.Location
        ])
        .Distinct(StringComparer.OrdinalIgnoreCase)
        .Select(path => MetadataReference.CreateFromFile(path))
        .ToImmutableArray<MetadataReference>();

    private const string SupportSource = """
        global using System;
        global using AdventOfCode.Shared.Days;
        global using AdventOfCode.Shared.Services;
        global using Microsoft.Extensions.DependencyInjection;

        public abstract class BaseDay(IFileImporter importer) : Day(importer)
        {
            public override int DayNumber => 1;
            protected override long ProcessPartOne(string[] input) => 1;
            protected override long ProcessPartTwo(string[] input) => 2;
        }

        public static class RegistrationProbe
        {
            public static IServiceCollection Create(string? dayNamespace)
            {
                var services = new ServiceCollection();
                services.AddSingleton<IFileImporter>(_ => new FileImporter());
                services.AddSingleton<IScreenWriter>(_ => new ScreenWriter());
                AdventOfCode.Generated.GeneratedDays.Register(services, dayNamespace);
                return services;
            }
        }
        """;

    private const string DaysSource = """
        namespace Sample.Days
        {
            public class Second(IFileImporter importer, IScreenWriter writer) : BaseDay(importer)
            {
                public IScreenWriter Writer => writer;
            }

            public partial class First(IFileImporter importer) : BaseDay(importer);
            public partial class First { }
            public abstract class AbstractDay(IFileImporter importer) : BaseDay(importer);
            public interface IDerivedDay : IDay { }
            public class NotADay { }
        }

        namespace Sample.Days.Nested
        {
            public class Other(IFileImporter importer) : BaseDay(importer);
        }
        """;

    [Fact]
    public void RegistrationsResolveInOrderWithSingletonLifetimesAndConstructorDependencies()
    {
        var (compilation, result) = Generate(DaysSource);
        Assert.Empty(result.Diagnostics);

        using var provider = CompileServices(compilation, "Sample.Days").BuildServiceProvider();
        var days = provider.GetServices<IDay>().ToArray();
        Assert.Equal(["Sample.Days.First", "Sample.Days.Second"], days.Select(day => day.GetType().FullName));
        var secondResolution = provider.GetServices<IDay>().ToArray();
        Assert.Same(days[0], secondResolution[0]);
        Assert.Same(days[1], secondResolution[1]);
        Assert.Same(provider.GetRequiredService<IScreenWriter>(),
            days[1].GetType().GetProperty("Writer")!.GetValue(days[1]));
    }

    [Theory]
    [InlineData("Sample.Days.Nested", "Sample.Days.Nested.Other")]
    [InlineData("sample.days", null)]
    [InlineData("Missing", null)]
    [InlineData("", null)]
    [InlineData(null, null)]
    public void NamespaceFilterIsExact(string? dayNamespace, string? expectedDay)
    {
        var (compilation, result) = Generate(DaysSource);
        Assert.Empty(result.Diagnostics);
        using var provider = CompileServices(compilation, dayNamespace).BuildServiceProvider();
        Assert.Equal(expectedDay is null ? [] : new[] { expectedDay },
            provider.GetServices<IDay>().Select(day => day.GetType().FullName));
    }

    [Fact]
    public void DirectInterfaceImplementationInGlobalNamespaceIsDiscovered()
    {
        var (compilation, result) = Generate("""
            public class DirectDay : IDay
            {
                public int DayNumber => 1;
                public System.Threading.Tasks.Task<(long answer, long duration)> ProcessPartAsync(
                    AdventOfCode.Shared.Enums.Part part) => System.Threading.Tasks.Task.FromResult((1L, 0L));
            }
            """);
        Assert.Empty(result.Diagnostics);
        using var provider = CompileServices(compilation, null).BuildServiceProvider();
        Assert.Equal("DirectDay", Assert.Single(provider.GetServices<IDay>()).GetType().FullName);
    }

    [Fact]
    public void EmptyCompilationStillGeneratesACompilableRegistrationMethod()
    {
        var (compilation, result) = Generate("");
        Assert.Empty(result.Diagnostics);
        using var provider = CompileServices(compilation, "Sample.Days").BuildServiceProvider();
        Assert.Empty(provider.GetServices<IDay>());
    }

    [Theory]
    [InlineData("public class Generic<T>(IFileImporter importer) : BaseDay(importer);", "AOCGEN001")]
    [InlineData("file class Hidden(IFileImporter importer) : BaseDay(importer);", "AOCGEN001")]
    [InlineData("public class Outer<T> { public class Nested(IFileImporter importer) : BaseDay(importer); }", "AOCGEN001")]
    [InlineData("public class Outer { private class Nested(IFileImporter importer) : BaseDay(importer); }", "AOCGEN001")]
    [InlineData("public class Hidden : BaseDay { private Hidden(IFileImporter importer) : base(importer) { } }", "AOCGEN002")]
    [InlineData("public class Ambiguous : BaseDay { public Ambiguous() : base(null!) { } public Ambiguous(IFileImporter importer) : base(importer) { } }", "AOCGEN002")]
    [InlineData("public class ByRef : BaseDay { public ByRef(ref IFileImporter importer) : base(importer) { } }", "AOCGEN002")]
    [InlineData("public class ValueParameter(int value) : BaseDay(null!);", "AOCGEN002")]
    public void UnsupportedDaysProduceActionableBuildErrors(string declaration, string expectedDiagnostic)
    {
        var (compilation, result) = Generate($"namespace Sample.Days {{ {declaration} }}");
        var diagnostic = Assert.Single(result.Diagnostics);
        Assert.Equal(expectedDiagnostic, diagnostic.Id);
        Assert.Equal(DiagnosticSeverity.Error, diagnostic.Severity);
        Assert.True(diagnostic.Location.IsInSource);
        Assert.Empty(compilation.GetDiagnostics().Where(d => d.Severity == DiagnosticSeverity.Error));
    }

    [Fact]
    public void AddingADayUpdatesTheGeneratedRegistrations()
    {
        var compilation = CreateCompilation("");
        GeneratorDriver driver = CSharpGeneratorDriver.Create(new DayRegistrationGenerator());
        driver = driver.RunGenerators(compilation);
        Assert.DoesNotContain("new global::Sample.Days.First", GeneratedSource(driver.GetRunResult()));

        compilation = compilation.AddSyntaxTrees(CSharpSyntaxTree.ParseText(DaysSource));
        driver = driver.RunGenerators(compilation);
        var result = driver.GetRunResult();
        Assert.Empty(result.Diagnostics);
        Assert.Contains("new global::Sample.Days.First", GeneratedSource(result));
        Assert.Contains("new global::Sample.Days.Second", GeneratedSource(result));
    }

    private static CSharpCompilation CreateCompilation(string source) => CSharpCompilation.Create(
        $"GeneratedDaysTests_{Guid.NewGuid():N}",
        [CSharpSyntaxTree.ParseText(SupportSource), CSharpSyntaxTree.ParseText(source)],
        References,
        new CSharpCompilationOptions(OutputKind.DynamicallyLinkedLibrary, nullableContextOptions: NullableContextOptions.Enable));

    private static (Compilation Compilation, GeneratorDriverRunResult Result) Generate(string source)
    {
        GeneratorDriver driver = CSharpGeneratorDriver.Create(new DayRegistrationGenerator());
        driver = driver.RunGeneratorsAndUpdateCompilation(CreateCompilation(source), out var compilation, out _);
        return (compilation, driver.GetRunResult());
    }

    private static string GeneratedSource(GeneratorDriverRunResult result) =>
        Assert.Single(Assert.Single(result.Results).GeneratedSources).SourceText.ToString();

    private static IServiceCollection CompileServices(Compilation compilation, string? dayNamespace)
    {
        using var stream = new MemoryStream();
        var result = compilation.Emit(stream);
        Assert.True(result.Success, string.Join(Environment.NewLine, result.Diagnostics));
        var assembly = Assembly.Load(stream.ToArray());
        var method = assembly.GetType("RegistrationProbe")!.GetMethod("Create")!;
        return Assert.IsAssignableFrom<IServiceCollection>(method.Invoke(null, [dayNamespace]));
    }
}