using Microsoft.Net.Http.Headers;
using ReactionLab.Gateway.Sessions;
using Yarp.ReverseProxy.Configuration;

namespace ReactionLab.Gateway.Forwarding;

internal static class SessionForwarding
{
    public const string ForwardedSessionItem = "ReactionLab.Gateway.ForwardedSession";

    private const string IdentityClusterId = "identity";
    private const string IdentityCookiePrefix = "__Host-identity";
    private const string SessionMetadata = "Session";
    private const string Forwarded = "Forwarded";

    public static IReverseProxyApplicationBuilder UseSessionForwarding(this IReverseProxyApplicationBuilder proxy)
    {
        proxy.Use(ForwardAsync);

        return proxy;
    }

    public static bool ReachesIdentity(RouteConfig route) => route.ClusterId == IdentityClusterId;

    public static bool ForwardsSession(RouteConfig route) =>
        route.Metadata?.GetValueOrDefault(SessionMetadata) == Forwarded;

    private static async Task ForwardAsync(HttpContext httpContext, Func<Task> next)
    {
        var request = httpContext.Request;
        var route = httpContext.GetReverseProxyFeature().Route.Config;
        var sessionId = ForwardsSession(route) ? SessionCookie.Read(request) : null;

        KeepIdentityCookies(request, ReachesIdentity(route));
        request.Headers.Remove(HeaderNames.Authorization);

        if (sessionId is null)
        {
            await next();

            return;
        }

        SessionAccess access;

        try
        {
            access = await httpContext.RequestServices.GetRequiredService<SessionTokens>()
                .GetAccessAsync(sessionId, httpContext.RequestAborted);
        }
        catch (Exception ex) when (SessionStore.IsUnreachable(ex))
        {
            await GatewayResults.Unavailable(httpContext).ExecuteAsync(httpContext);

            return;
        }

        if (access.Status is SessionAccessStatus.Unavailable)
        {
            await GatewayResults.Unavailable(httpContext).ExecuteAsync(httpContext);

            return;
        }

        if (access.Session is { } session)
        {
            request.Headers.Authorization = "Bearer " + session.AccessToken;
            httpContext.Items[ForwardedSessionItem] = new ForwardedSession(sessionId, session);
        }

        await next();
    }

    private static void KeepIdentityCookies(HttpRequest request, bool toIdentity)
    {
        string[] kept = toIdentity
            ?
            [
                .. request.Headers.Cookie
                    .SelectMany(header => (header ?? string.Empty).Split(';'))
                    .Select(pair => pair.Trim())
                    .Where(pair => pair.StartsWith(IdentityCookiePrefix, StringComparison.Ordinal))
            ]
            : [];

        if (kept.Length == 0)
        {
            request.Headers.Remove(HeaderNames.Cookie);
        }
        else
        {
            request.Headers.Cookie = string.Join("; ", kept);
        }
    }
}
