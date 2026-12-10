using System.Collections.Concurrent;
using OpenIddict.Abstractions;
using OpenIddict.Client;
using static OpenIddict.Abstractions.OpenIddictConstants;
using static OpenIddict.Client.OpenIddictClientModels;

namespace ReactionLab.Gateway.Sessions;

internal sealed class SessionTokens(
    SessionStore sessions,
    OpenIddictClientService openIdClient,
    TimeProvider timeProvider,
    ILogger<SessionTokens> logger)
{
    private const int RedeemAttempts = 2;

    private static readonly TimeSpan RenewalMargin = TimeSpan.FromMinutes(1);
    private static readonly TimeSpan UsableMargin = TimeSpan.FromSeconds(5);
    private static readonly TimeSpan RenewalClaimLifetime = TimeSpan.FromSeconds(60);
    private static readonly TimeSpan ClaimWait = TimeSpan.FromSeconds(10);
    private static readonly TimeSpan StoreWait = TimeSpan.FromSeconds(50);
    private static readonly TimeSpan ConfigurationWait = TimeSpan.FromSeconds(5);
    private static readonly TimeSpan FirstRetryInterval = TimeSpan.FromMilliseconds(50);
    private static readonly TimeSpan LongestClaimPollInterval = TimeSpan.FromMilliseconds(500);
    private static readonly TimeSpan LongestStoreRetryInterval = TimeSpan.FromSeconds(2);

    private readonly ConcurrentDictionary<string, Lazy<Task<SessionAccess>>> _renewals = new();

    public async Task<SessionAccess> GetAccessAsync(string sessionId, CancellationToken cancellationToken)
    {
        if (await sessions.FindAsync(sessionId) is not { } session)
        {
            return SessionAccess.Ended;
        }

        if (IsFresh(session))
        {
            return SessionAccess.Granted(session);
        }

        var renewal = _renewals.GetOrAdd(
            sessionId,
            id => new Lazy<Task<SessionAccess>>(() => RenewOnceAsync(id)));

        return await renewal.Value.WaitAsync(cancellationToken);
    }

    public Task<SessionAccess> RenewNowAsync(string sessionId, long? rejectedVersion = null) =>
        RenewAsync(sessionId, forced: true, rejectedVersion);

    public async Task<string?> RotateAsync(string sessionId)
    {
        var claimant = NewClaimant();
        var givingUpAt = timeProvider.GetUtcNow() + ClaimWait;
        var pollInterval = FirstRetryInterval;

        while (!await sessions.TryClaimRenewalAsync(sessionId, claimant, RenewalClaimLifetime))
        {
            if (timeProvider.GetUtcNow() >= givingUpAt)
            {
                throw new TimeoutException("Another renewal of the session held its claim too long.");
            }

            await Task.Delay(pollInterval, timeProvider);
            pollInterval = Longer(pollInterval, LongestClaimPollInterval);
        }

        try
        {
            return await sessions.RotateAsync(sessionId);
        }
        finally
        {
            await ReleaseAsync(sessionId, claimant);
        }
    }

    public async Task<bool> EndAsync(string sessionId, GatewaySession? forwarded = null)
    {
        GatewaySession? session = null;

        try
        {
            session = await sessions.FindAsync(sessionId);

            if (session is null)
            {
                return false;
            }

            await sessions.DeleteAsync(sessionId);
        }
        catch (Exception ex) when (SessionStore.IsUnreachable(ex))
        {
            logger.LogWarning(ex, "A session couldn't be deleted from the store.");

            session ??= forwarded;
        }

        if (session is null)
        {
            return false;
        }

        await RevokeAsync(session);

        return true;
    }

    public async Task RevokeAsync(GatewaySession session)
    {
        if (!await IsIdentityReachableAsync())
        {
            logger.LogWarning(
                "Session {SessionId} couldn't be ended at Identity. It ends when it idles out.",
                session.IdentitySessionId);

            return;
        }

        try
        {
            await openIdClient.RevokeTokenAsync(new()
            {
                RegistrationId = IdentityClient.RegistrationId,
                Token = session.RefreshToken,
                TokenTypeHint = TokenTypeHints.RefreshToken
            });
        }
        catch (OpenIddictExceptions.ProtocolException ex)
        {
            logger.LogWarning(
                ex,
                "Identity couldn't end session {SessionId}. It ends when it idles out.",
                session.IdentitySessionId);
        }
    }

    private async Task<SessionAccess> RenewOnceAsync(string sessionId)
    {
        try
        {
            return await RenewAsync(sessionId, forced: false, rejectedVersion: null);
        }
        finally
        {
            _renewals.TryRemove(sessionId, out _);
        }
    }

    private async Task<SessionAccess> RenewAsync(string sessionId, bool forced, long? rejectedVersion)
    {
        var claimant = NewClaimant();
        var givingUpAt = timeProvider.GetUtcNow() + ClaimWait;
        var pollInterval = FirstRetryInterval;

        while (!await sessions.TryClaimRenewalAsync(sessionId, claimant, RenewalClaimLifetime))
        {
            if (await sessions.FindAsync(sessionId) is not { } latest)
            {
                return SessionAccess.Ended;
            }

            if (IsSettled(latest, forced, rejectedVersion))
            {
                return SessionAccess.Granted(latest);
            }

            if (timeProvider.GetUtcNow() >= givingUpAt)
            {
                logger.LogWarning(
                    "A session renewal waited {Seconds} s for another renewal of the same session.",
                    ClaimWait.TotalSeconds);

                return Unrenewed(latest);
            }

            await Task.Delay(pollInterval, timeProvider);
            pollInterval = Longer(pollInterval, LongestClaimPollInterval);
        }

        var storeUntil = timeProvider.GetUtcNow() + StoreWait;

        try
        {
            return await RefreshAsync(sessionId, forced, rejectedVersion, storeUntil);
        }
        finally
        {
            await ReleaseAsync(sessionId, claimant);
        }
    }

    private async Task<SessionAccess> RefreshAsync(
        string sessionId,
        bool forced,
        long? rejectedVersion,
        DateTimeOffset storeUntil)
    {
        if (await sessions.FindAsync(sessionId) is not { } session)
        {
            return SessionAccess.Ended;
        }

        if (IsSettled(session, forced, rejectedVersion))
        {
            return SessionAccess.Granted(session);
        }

        if (!await IsIdentityReachableAsync())
        {
            return await UnrenewedAsync(sessionId, session, forced);
        }

        RefreshTokenAuthenticationResult? result;

        try
        {
            result = await RedeemAsync(session);
        }
        catch (OpenIddictExceptions.ProtocolException ex) when (ex.Error is Errors.InvalidGrant)
        {
            await sessions.DeleteAsync(sessionId);

            logger.LogInformation(
                "Identity ended session {SessionId}, so its gateway session ended too.",
                session.IdentitySessionId);

            return SessionAccess.Ended;
        }

        if (result is null)
        {
            return await UnrenewedAsync(sessionId, session, forced);
        }

        var renewed = GatewaySession.Describe(
            result.Principal,
            result.AccessToken,
            result.AccessTokenExpirationDate,
            result.RefreshToken,
            timeProvider.GetUtcNow());

        if (renewed is null || !renewed.IsSameSession(session))
        {
            await sessions.DeleteAsync(sessionId);

            logger.LogError(
                "Identity renewed session {SessionId} with tokens that describe another session, so it ended.",
                session.IdentitySessionId);

            return SessionAccess.Ended;
        }

        return await StoreAsync(sessionId, renewed with { Version = session.Version + 1 }, storeUntil);
    }

    private async Task<RefreshTokenAuthenticationResult?> RedeemAsync(GatewaySession session)
    {
        for (var attempt = 1; ; attempt++)
        {
            try
            {
                return await openIdClient.AuthenticateWithRefreshTokenAsync(new()
                {
                    RegistrationId = IdentityClient.RegistrationId,
                    RefreshToken = session.RefreshToken,
                    DisableUserInfo = true
                });
            }
            catch (OpenIddictExceptions.ProtocolException ex)
                when (ex.Error is Errors.ServerError or Errors.TemporarilyUnavailable)
            {
                logger.LogWarning(
                    ex,
                    "Identity couldn't renew session {SessionId} (attempt {Attempt} of {Attempts}).",
                    session.IdentitySessionId,
                    attempt,
                    RedeemAttempts);

                if (attempt == RedeemAttempts)
                {
                    return null;
                }
            }
        }
    }

    private async Task<SessionAccess> StoreAsync(string sessionId, GatewaySession renewed, DateTimeOffset storeUntil)
    {
        var retryInterval = FirstRetryInterval;

        for (var attempt = 1; ; attempt++)
        {
            try
            {
                if (await sessions.ReplaceAsync(sessionId, renewed))
                {
                    return SessionAccess.Granted(renewed);
                }

                await RevokeAsync(renewed);

                return SessionAccess.Ended;
            }
            catch (Exception ex) when (SessionStore.IsUnreachable(ex))
            {
                if (timeProvider.GetUtcNow() >= storeUntil)
                {
                    logger.LogError(
                        ex,
                        "Renewed tokens for session {SessionId} couldn't be stored.",
                        renewed.IdentitySessionId);

                    throw;
                }

                if (attempt == 1)
                {
                    logger.LogWarning(
                        ex,
                        "Renewed tokens for session {SessionId} couldn't be stored yet.",
                        renewed.IdentitySessionId);
                }
            }

            await Task.Delay(retryInterval, timeProvider);
            retryInterval = Longer(retryInterval, LongestStoreRetryInterval);
        }
    }

    private async Task<SessionAccess> UnrenewedAsync(string sessionId, GatewaySession session, bool forced)
    {
        if (!forced)
        {
            return Unrenewed(session);
        }

        var marked = session with { AccessTokenExpiresAt = timeProvider.GetUtcNow(), Version = session.Version + 1 };

        await sessions.ReplaceAsync(sessionId, marked);

        return SessionAccess.Unavailable(marked);
    }

    private async Task<bool> IsIdentityReachableAsync()
    {
        using var waiting = new CancellationTokenSource(ConfigurationWait, timeProvider);

        try
        {
            await openIdClient.GetServerConfigurationByRegistrationIdAsync(IdentityClient.RegistrationId, waiting.Token);

            return true;
        }
        catch (Exception ex) when (ex is InvalidOperationException
            or OperationCanceledException
            or OpenIddictExceptions.ProtocolException
            or HttpRequestException)
        {
            logger.LogWarning(ex, "Identity's configuration couldn't be read.");

            return false;
        }
    }

    private async Task ReleaseAsync(string sessionId, string claimant)
    {
        try
        {
            await sessions.ReleaseRenewalAsync(sessionId, claimant);
        }
        catch (Exception ex) when (SessionStore.IsUnreachable(ex))
        {
            logger.LogWarning(ex, "A renewal claim couldn't be released. It lapses on its own.");
        }
    }

    private SessionAccess Unrenewed(GatewaySession session) =>
        session.AccessTokenExpiresAt > timeProvider.GetUtcNow() + UsableMargin
            ? SessionAccess.Granted(session)
            : SessionAccess.Unavailable(session);

    private bool IsSettled(GatewaySession session, bool forced, long? rejectedVersion) =>
        forced ? rejectedVersion is { } rejected && session.Version > rejected : IsFresh(session);

    private bool IsFresh(GatewaySession session)
    {
        var lifetime = session.AccessTokenExpiresAt - session.AccessTokenReceivedAt;
        var margin = TimeSpan.FromTicks(Math.Clamp(lifetime.Ticks / 2, 0, RenewalMargin.Ticks));

        return session.AccessTokenExpiresAt > timeProvider.GetUtcNow() + margin;
    }

    private static string NewClaimant() => Guid.NewGuid().ToString("N");

    private static TimeSpan Longer(TimeSpan interval, TimeSpan longest) =>
        interval * 2 < longest ? interval * 2 : longest;
}
