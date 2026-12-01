using AdventOfCode.Shared.Days;
using Microsoft.Extensions.DependencyInjection;

namespace AdventOfCode.Shared.Services
{
    public static class Runner
    {
        public static IDayRunner CreateRunner(Action<IServiceCollection> registerDays)
        {
            ArgumentNullException.ThrowIfNull(registerDays);
            ServiceCollection services = new();
            services
                .AddSingleton<IFileImporter>(_ => new FileImporter())
                .AddSingleton<IScreenWriter>(_ => new ScreenWriter())
                .AddSingleton<IDayRunner>(provider => new DayRunner(
                    provider.GetServices<IDay>(), provider.GetRequiredService<IScreenWriter>()));

            registerDays(services);

            return services
                .BuildServiceProvider()
                .GetRequiredService<IDayRunner>();
        }
    }
}
