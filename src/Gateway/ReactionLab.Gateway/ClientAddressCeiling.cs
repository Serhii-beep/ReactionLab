using System.Globalization;
using System.Net;
using System.Net.Sockets;
using System.Threading.RateLimiting;
using Microsoft.AspNetCore.RateLimiting;

namespace ReactionLab.Gateway;

internal static class ClientAddressCeiling
{
    public const string SignInPolicy = "sign-in";
    public const string PasswordCheckPolicy = "password-check";

    private const int RequestsPerSecond = 2000;
    private const int BurstRequests = 20000;
    private const int SignInStepsPerSecond = 200;
    private const int BurstSignInSteps = 600;
    private const int PasswordChecksPerSecond = 50;
    private const int BurstPasswordChecks = 150;
    private const int IPv6SubnetPrefixBytes = 8;

    public static void Configure(RateLimiterOptions options)
    {
        options.RejectionStatusCode = StatusCodes.Status429TooManyRequests;
        options.OnRejected = (context, _) =>
        {
            if (context.Lease.TryGetMetadata(MetadataName.RetryAfter, out var retryAfter))
            {
                context.HttpContext.Response.Headers.RetryAfter = ((int)Math.Ceiling(retryAfter.TotalSeconds)).ToString(CultureInfo.InvariantCulture);
            }

            return ValueTask.CompletedTask;
        };

        options.GlobalLimiter = PartitionedRateLimiter.Create<HttpContext, IPAddress>(httpContext =>
            NetworkBudget(httpContext, BurstRequests, RequestsPerSecond));

        options.AddPolicy(SignInPolicy, httpContext =>
            NetworkBudget(httpContext, BurstSignInSteps, SignInStepsPerSecond));

        options.AddPolicy(PasswordCheckPolicy, httpContext =>
            NetworkBudget(httpContext, BurstPasswordChecks, PasswordChecksPerSecond));
    }

    private static RateLimitPartition<IPAddress> NetworkBudget(HttpContext httpContext, int burst, int perSecond) =>
        RateLimitPartition.GetTokenBucketLimiter(
            ClientNetwork(httpContext.Connection.RemoteIpAddress),
            _ => new TokenBucketRateLimiterOptions
            {
                TokenLimit = burst,
                TokensPerPeriod = perSecond,
                ReplenishmentPeriod = TimeSpan.FromSeconds(1),
                QueueLimit = 0
            });

    private static IPAddress ClientNetwork(IPAddress? address)
    {
        if (address is null)
        {
            return IPAddress.None;
        }

        if (address.IsIPv4MappedToIPv6)
        {
            return address.MapToIPv4();
        }

        if (address.AddressFamily != AddressFamily.InterNetworkV6)
        {
            return address;
        }

        Span<byte> bytes = stackalloc byte[16];
        address.TryWriteBytes(bytes, out _);
        bytes[IPv6SubnetPrefixBytes..].Clear();

        return new IPAddress(bytes);
    }
}
