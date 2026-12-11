namespace ReactionLab.Gateway.Budgets;

internal static class BudgetSetup
{
    public static IServiceCollection AddRequestBudgets(this IServiceCollection services)
    {
        services.AddSingleton<BudgetStore>();
        services.AddSingleton<DeviceCookie>();
        services.AddSingleton<BudgetMetrics>();
        services.AddSingleton<BudgetGate>();

        services.AddOpenTelemetry().WithMetrics(metrics => metrics.AddMeter(BudgetMetrics.MeterName));

        return services;
    }
}
