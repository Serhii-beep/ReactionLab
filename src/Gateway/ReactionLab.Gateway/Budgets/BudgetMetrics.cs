using System.Diagnostics.Metrics;

namespace ReactionLab.Gateway.Budgets;

internal sealed class BudgetMetrics
{
    public const string MeterName = "ReactionLab.Gateway";

    private const string BudgetTag = "reactionlab.gateway.budget";

    private readonly Counter<long> _refusals;
    private readonly Counter<long> _uncounted;

    public BudgetMetrics(IMeterFactory meterFactory)
    {
        var meter = meterFactory.Create(MeterName);

        _refusals = meter.CreateCounter<long>(
            "reactionlab.gateway.budget.refusals",
            description: "Requests refused because a budget was spent.");

        _uncounted = meter.CreateCounter<long>(
            "reactionlab.gateway.budget.uncounted",
            description: "Requests that Redis couldn't count.");
    }

    public void RecordRefusal(RequestBudget budget) =>
        _refusals.Add(1, new KeyValuePair<string, object?>(BudgetTag, budget.Name));

    public void RecordUncounted(RequestBudget budget, Exception exception) =>
        _uncounted.Add(
            1,
            new KeyValuePair<string, object?>(BudgetTag, budget.Name),
            new KeyValuePair<string, object?>("error.type", exception.GetType().Name));
}
