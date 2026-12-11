using Microsoft.Net.Http.Headers;
using ReactionLab.Gateway.Budgets;
using ReactionLab.Gateway.Sessions;
using Yarp.ReverseProxy.Configuration;

namespace ReactionLab.Gateway.Forwarding;

internal static class SessionForwarding
{
    public const string ForwardedSessionItem = "ReactionLab.Gateway.ForwardedSession";

    private const string IdentityClusterId = "identity";
    private const string IdentityCookiePrefix = "__Host-identity";

    public static IReverseProxyApplicationBuilder UseSessionForwarding(this IReverseProxyApplicationBuilder proxy)
    {
        proxy.Use(ForwardAsync);

        return proxy;
    }

    public static bool ReachesIdentity(RouteConfig route) => route.ClusterId == IdentityClusterId;

    public static bool IsIdentityCookie(string? cookie) =>
        cookie?.StartsWith(IdentityCookiePrefix, StringComparison.Ordinal) is true;

    private static async Task ForwardAsync(HttpContext httpContext, Func<Task> next)
    {
        var request = httpContext.Request;
        var route = httpContext.GetReverseProxyFeature().Route.Config;
        ForwardedSession? forwarded = null;

        if (route.ForwardsSession() && SessionCookie.Read(request) is { } sessionId)
        {
            var access = await FindAccessAsync(httpContext, sessionId);

            if (access.Status is SessionAccessStatus.Unavailable)
            {
                await GatewayResults.Unavailable(httpContext).ExecuteAsync(httpContext);

                return;
            }

            if (access.Session is { } session)
            {
                forwarded = new ForwardedSession(sessionId, session);
            }
        }

        if (await AdmitAsync(httpContext, route, forwarded) is { } refusal)
        {
            await refusal.ExecuteAsync(httpContext);

            return;
        }

        KeepIdentityCookies(request, ReachesIdentity(route));
        request.Headers.Remove(HeaderNames.Authorization);

        if (forwarded is not null)
        {
            request.Headers.Authorization = "Bearer " + forwarded.Session.AccessToken;
            httpContext.Items[ForwardedSessionItem] = forwarded;
        }

        await next();
    }

    private static async Task<SessionAccess> FindAccessAsync(HttpContext httpContext, string sessionId)
    {
        try
        {
            return await httpContext.RequestServices.GetRequiredService<SessionTokens>()
                .GetAccessAsync(sessionId, httpContext.RequestAborted);
        }
        catch (Exception ex) when (SessionStore.IsUnreachable(ex))
        {
            return new SessionAccess(SessionAccessStatus.Unavailable, null);
        }
    }

    private static async Task<IResult?> AdmitAsync(
        HttpContext httpContext,
        RouteConfig route,
        ForwardedSession? forwarded)
    {
        var gate = httpContext.RequestServices.GetRequiredService<BudgetGate>();
        var isRead = httpContext.Request.IsRead();

        if (forwarded is not null)
        {
            return await gate.AdmitSessionAsync(
                httpContext,
                forwarded.Session,
                isLimitedChange: !isRead && route.LimitsChanges());
        }

        return FindNetworkBudget(route, isRead) is { } budget
            ? await gate.AdmitNetworkAsync(httpContext, budget)
            : null;
    }

    private static RequestBudget? FindNetworkBudget(RouteConfig route, bool isRead)
    {
        var spendsFromNetwork = (route.ForwardsSession() || ReachesIdentity(route)) && !route.SpendsNothing();

        if (!spendsFromNetwork)
        {
            return null;
        }

        if (route.SpendsRegistrations())
        {
            return RequestBudget.Registrations;
        }

        return isRead ? RequestBudget.SignInSteps : RequestBudget.PasswordChecks;
    }

    private static void KeepIdentityCookies(HttpRequest request, bool toIdentity)
    {
        string[] kept = toIdentity
            ?
            [
                .. request.Headers.Cookie
                    .SelectMany(header => (header ?? string.Empty).Split(';'))
                    .Select(pair => pair.Trim())
                    .Where(IsIdentityCookie)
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
