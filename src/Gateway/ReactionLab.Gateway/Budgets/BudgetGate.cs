using System.Diagnostics;
using System.Threading.RateLimiting;
using ReactionLab.Gateway.Sessions;

namespace ReactionLab.Gateway.Budgets;

internal sealed class BudgetGate(BudgetStore store, DeviceCookie deviceCookie, BudgetMetrics metrics) : IDisposable
{
    private readonly PartitionedRateLimiter<Spending> _localBudgets =
        PartitionedRateLimiter.Create<Spending, Spending>(
            spending => RateLimitPartition.GetTokenBucketLimiter(spending, LocalBucket));

    public async Task<IResult?> AdmitSessionAsync(HttpContext httpContext, GatewaySession session, bool isLimitedChange)
    {
        var account = OnOneNode(session.AccountId);
        var accountSession = $"{account}:{session.IdentitySessionId}";

        Spending[] spendings =
        [
            new(RequestBudget.Session, accountSession),
            new(RequestBudget.Account, account)
        ];

        if (isLimitedChange)
        {
            spendings =
            [
                .. spendings,
                new(RequestBudget.SessionChanges, accountSession),
                new(RequestBudget.AccountChanges, account)
            ];
        }

        return Answer(httpContext, await SpendAsync(spendings));
    }

    public async Task<IResult?> AdmitNetworkAsync(HttpContext httpContext, RequestBudget budget)
    {
        if (IsMadeInTheBackground(httpContext.Request))
        {
            return GatewayResults.Failure(httpContext, SessionErrors.MadeInTheBackground);
        }

        var network = OnOneNode(ClientAddressCeiling.ClientNetwork(httpContext.Connection.RemoteIpAddress).ToString());

        if (budget != RequestBudget.Registrations && await TrySpendAsDeviceAsync(httpContext.Request, network))
        {
            return null;
        }

        return Answer(httpContext, await SpendAsync(new Spending(budget, network)));
    }

    public void Dispose() => _localBudgets.Dispose();

    private async Task<bool> TrySpendAsDeviceAsync(HttpRequest request, string network) =>
        deviceCookie.ReadAccountId(request) is { } accountId
        && await SpendAsync(
            new Spending(RequestBudget.Device, $"{network}:{accountId}"),
            new Spending(RequestBudget.NetworkDevices, network)) is null;

    private async Task<BudgetRefusal?> SpendAsync(params Spending[] spendings)
    {
        try
        {
            return await store.SpendAsync(spendings);
        }
        catch (Exception ex) when (BudgetStore.CouldNotCount(ex))
        {
            metrics.RecordUncounted(spendings[0].Budget, ex);
            Activity.Current?.AddException(ex);

            return SpendLocally(spendings);
        }
    }

    private BudgetRefusal? SpendLocally(Spending[] spendings)
    {
        foreach (var spending in spendings)
        {
            using var lease = _localBudgets.AttemptAcquire(spending);

            if (!lease.IsAcquired)
            {
                return new BudgetRefusal(spending.Budget, spending.Budget.Interval);
            }
        }

        return null;
    }

    private IResult? Answer(HttpContext httpContext, BudgetRefusal? refusal)
    {
        if (refusal is not { } refused)
        {
            return null;
        }

        metrics.RecordRefusal(refused.Budget);

        return GatewayResults.TooManyRequests(httpContext, refused.RetryAfter);
    }

    private static string OnOneNode(string spender) => $"{{{spender}}}";

    private static bool IsMadeInTheBackground(HttpRequest request) =>
        request.Headers.ContainsKey("Sec-Purpose")
        || (request.Headers["Sec-Fetch-Site"] == "cross-site" && request.Headers["Sec-Fetch-Dest"] != "document");

    private static TokenBucketRateLimiterOptions LocalBucket(Spending spending) =>
        new()
        {
            TokenLimit = spending.Budget.RequestsAtOnce,
            TokensPerPeriod = 1,
            ReplenishmentPeriod = spending.Budget.Interval,
            QueueLimit = 0
        };
}
