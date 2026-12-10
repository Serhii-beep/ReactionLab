using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using Microsoft.AspNetCore.DataProtection;
using StackExchange.Redis;

namespace ReactionLab.Gateway.Sessions;

internal sealed class SessionStore(
    IConnectionMultiplexer redis,
    IDataProtectionProvider dataProtection,
    ILogger<SessionStore> logger)
{
    private const string KeyPrefix = "gateway:session:";
    private const string RenewalKeyPrefix = "gateway:session-renewal:";
    private const string ProtectionPurpose = "ReactionLab.Gateway.Sessions.v1";

    private static readonly TimeSpan IdleTimeout = TimeSpan.FromDays(14);

    private readonly IDataProtector _protector = dataProtection.CreateProtector(ProtectionPurpose);

    private IDatabase Database => redis.GetDatabase();

    public static bool IsUnreachable(Exception exception) =>
        exception is RedisException or RedisTimeoutException or CryptographicException { InnerException: not null };

    public async Task<string> CreateAsync(GatewaySession session)
    {
        var sessionId = SessionCookie.NewSessionId();
        var hash = Hash(sessionId);

        return await Database.StringSetAsync(Key(hash), Protect(hash, session), IdleTimeout, When.NotExists)
            ? sessionId
            : throw new InvalidOperationException("A new session id is already in use.");
    }

    public async Task<GatewaySession?> FindAsync(string sessionId)
    {
        var hash = Hash(sessionId);
        var stored = await Database.StringGetAsync(Key(hash));

        if (stored.IsNull)
        {
            return null;
        }

        try
        {
            return JsonSerializer.Deserialize<GatewaySession>(Protector(hash).Unprotect((byte[])stored!));
        }
        catch (CryptographicException ex) when (ex.InnerException is null)
        {
            logger.LogWarning(ex, "A stored session couldn't be decrypted, so it counts as ended.");

            return null;
        }
        catch (JsonException ex)
        {
            logger.LogWarning(ex, "A stored session couldn't be read, so it counts as ended.");

            return null;
        }
    }

    public Task<bool> ReplaceAsync(string sessionId, GatewaySession session)
    {
        var hash = Hash(sessionId);

        return Database.StringSetAsync(Key(hash), Protect(hash, session), IdleTimeout, When.Exists);
    }

    public Task DeleteAsync(string sessionId) => Database.KeyDeleteAsync(Key(Hash(sessionId)));

    public async Task<string?> RotateAsync(string sessionId)
    {
        if (await FindAsync(sessionId) is not { } session)
        {
            return null;
        }

        var hash = Hash(sessionId);
        var rotatedId = SessionCookie.NewSessionId();
        var rotatedHash = Hash(rotatedId);
        var transaction = Database.CreateTransaction();

        transaction.AddCondition(Condition.KeyExists(Key(hash)));

        var stored = transaction.StringSetAsync(
            Key(rotatedHash),
            Protect(rotatedHash, session),
            IdleTimeout,
            When.NotExists);

        _ = transaction.KeyDeleteAsync(Key(hash));

        return await transaction.ExecuteAsync() && await stored ? rotatedId : null;
    }

    public Task<bool> TryClaimRenewalAsync(string sessionId, string claimant, TimeSpan lifetime) =>
        Database.LockTakeAsync(RenewalKey(sessionId), claimant, lifetime);

    public Task ReleaseRenewalAsync(string sessionId, string claimant) =>
        Database.LockReleaseAsync(RenewalKey(sessionId), claimant);

    private byte[] Protect(string hash, GatewaySession session) =>
        Protector(hash).Protect(JsonSerializer.SerializeToUtf8Bytes(session));

    private IDataProtector Protector(string hash) => _protector.CreateProtector(hash);

    private static RedisKey Key(string hash) => KeyPrefix + hash;

    private static RedisKey RenewalKey(string sessionId) => RenewalKeyPrefix + Hash(sessionId);

    private static string Hash(string sessionId) =>
        Convert.ToHexStringLower(SHA256.HashData(Encoding.ASCII.GetBytes(sessionId)));
}
