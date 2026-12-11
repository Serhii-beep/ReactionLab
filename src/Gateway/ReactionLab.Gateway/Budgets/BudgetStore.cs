using StackExchange.Redis;

namespace ReactionLab.Gateway.Budgets;

internal sealed class BudgetStore(IConnectionMultiplexer redis)
{
    private const string KeyPrefix = "gateway:budget:";

    private const string SpendScript =
        """
        local time = redis.call('TIME')
        local now = time[1] * 1000000 + time[2]
        local full_at = {}
        local refused_by, longest_wait = 0, 0

        for i, key in ipairs(KEYS) do
            local interval = tonumber(ARGV[2 * i - 1])
            local at_once = tonumber(ARGV[2 * i])

            full_at[i] = math.max(tonumber(redis.call('GET', key) or 0), now) + interval

            local wait = full_at[i] - at_once * interval - now

            if wait > longest_wait then
                refused_by, longest_wait = i, wait
            end
        end

        if refused_by == 0 then
            for i, key in ipairs(KEYS) do
                redis.call('SET', key, full_at[i], 'PX', math.ceil((full_at[i] - now) / 1000))
            end
        end

        return { refused_by, math.ceil(longest_wait) }
        """;

    private static readonly TimeSpan AnswerWait = TimeSpan.FromMilliseconds(250);

    public static bool CouldNotCount(Exception exception) => exception is RedisException or TimeoutException;

    public async Task<BudgetRefusal?> SpendAsync(params Spending[] spendings)
    {
        if (!redis.IsConnected)
        {
            throw new RedisConnectionException(ConnectionFailureType.UnableToConnect, "Redis isn't connected.");
        }

        var keys = new RedisKey[spendings.Length];
        var limits = new RedisValue[spendings.Length * 2];

        for (var index = 0; index < spendings.Length; index++)
        {
            var (budget, spender) = spendings[index];

            keys[index] = $"{KeyPrefix}{budget.Name}:{spender}";
            limits[index * 2] = budget.Interval.TotalMicroseconds;
            limits[(index * 2) + 1] = budget.RequestsAtOnce;
        }

        var answer = (long[]?)await redis.GetDatabase()
            .ScriptEvaluateAsync(SpendScript, keys, limits)
            .WaitAsync(AnswerWait);

        return answer is [> 0 and var refusedBy, var wait]
            ? new BudgetRefusal(spendings[refusedBy - 1].Budget, TimeSpan.FromMicroseconds(wait))
            : null;
    }
}
