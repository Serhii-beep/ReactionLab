using System.Net;
using Microsoft.Net.Http.Headers;
using ReactionLab.Gateway.Sessions;
using Yarp.ReverseProxy.Transforms;
using Yarp.ReverseProxy.Transforms.Builder;

namespace ReactionLab.Gateway.Forwarding;

internal sealed class ResponseFollowUps : ITransformProvider
{
    private const string AccountPath = "/api/v1/account";

    public void ValidateRoute(TransformRouteValidationContext context)
    {
        foreach (var unknown in context.Route.FindUnknownMetadata())
        {
            context.Errors.Add(new InvalidOperationException(
                $"Route '{context.Route.RouteId}' has metadata the gateway doesn't know: {unknown}."));
        }
    }

    public void ValidateCluster(TransformClusterValidationContext context)
    {
    }

    public void Apply(TransformBuilderContext context)
    {
        if (SessionForwarding.ReachesIdentity(context.Route))
        {
            context.AddResponseTransform(KeepIdentityCookies);
        }
        else
        {
            context.AddResponseTransform(DropCookies);
        }

        if (context.Route.ForwardsSession())
        {
            context.AddResponseTransform(FollowSessionAsync);
        }
    }

    private static ValueTask DropCookies(ResponseTransformContext context)
    {
        context.HttpContext.Response.Headers.Remove(HeaderNames.SetCookie);

        return ValueTask.CompletedTask;
    }

    private static ValueTask KeepIdentityCookies(ResponseTransformContext context)
    {
        var headers = context.HttpContext.Response.Headers;

        headers.SetCookie = headers.SetCookie.Where(SessionForwarding.IsIdentityCookie).ToArray();

        return ValueTask.CompletedTask;
    }

    private static async ValueTask FollowSessionAsync(ResponseTransformContext context)
    {
        var httpContext = context.HttpContext;

        if (context.ProxyResponse is not { } response
            || httpContext.Items[SessionForwarding.ForwardedSessionItem] is not ForwardedSession forwarded)
        {
            return;
        }

        var services = httpContext.RequestServices;
        var tokens = services.GetRequiredService<SessionTokens>();
        var logger = services.GetRequiredService<ILogger<ResponseFollowUps>>();

        if (response.IsSuccessStatusCode && RotatesSecurityStamp(httpContext.Request))
        {
            await RotateAsync(httpContext, forwarded, tokens, logger);

            return;
        }

        try
        {
            if (response.StatusCode is HttpStatusCode.Unauthorized)
            {
                await tokens.RenewNowAsync(forwarded.SessionId, forwarded.Session.Version);
            }
            else if (response.IsSuccessStatusCode
                && ChangesClaims(httpContext.Request)
                && (await tokens.RenewNowAsync(forwarded.SessionId)).Status is not SessionAccessStatus.Granted)
            {
                logger.LogWarning("A session couldn't be renewed after its claims changed. Its next request renews it.");
            }
        }
        catch (Exception ex) when (SessionStore.IsUnreachable(ex))
        {
            logger.LogWarning(ex, "The session store couldn't follow up on a service's answer.");
        }
    }

    private static async Task RotateAsync(
        HttpContext httpContext,
        ForwardedSession forwarded,
        SessionTokens tokens,
        ILogger logger)
    {
        string? rotatedSessionId;

        try
        {
            rotatedSessionId = await tokens.RotateAsync(forwarded.SessionId);
        }
        catch (Exception ex) when (ex is TimeoutException || SessionStore.IsUnreachable(ex))
        {
            if (await tokens.EndAsync(forwarded.SessionId, forwarded.Session))
            {
                SessionCookie.Delete(httpContext.Response);

                logger.LogWarning(
                    ex,
                    "A session couldn't move to a new id after its security stamp changed, so it ended.");
            }

            return;
        }

        if (rotatedSessionId is not null)
        {
            SessionCookie.Write(
                httpContext.Response,
                rotatedSessionId,
                httpContext.RequestServices.GetRequiredService<TimeProvider>().GetUtcNow());
        }
    }

    private static bool RotatesSecurityStamp(HttpRequest request) =>
        HttpMethods.IsPost(request.Method)
            ? IsAccountPath(request, "/password-changes")
            : HttpMethods.IsDelete(request.Method)
                && (IsAccountPath(request, "/sessions")
                    || IsAccountPath(request, "/password")
                    || IsLoginPath(request));

    private static bool ChangesClaims(HttpRequest request) =>
        (HttpMethods.IsPut(request.Method) && IsAccountPath(request, "/active-organization"))
        || (HttpMethods.IsPatch(request.Method) && IsAccountPath(request, "/profile"));

    private static bool IsAccountPath(HttpRequest request, string path) =>
        request.Path.StartsWithSegments(AccountPath, StringComparison.OrdinalIgnoreCase, out var remainder)
        && string.Equals(remainder.Value?.TrimEnd('/'), path, StringComparison.OrdinalIgnoreCase);

    private static bool IsLoginPath(HttpRequest request) =>
        request.Path.StartsWithSegments(AccountPath + "/logins", StringComparison.OrdinalIgnoreCase, out var remainder)
        && remainder.Value?.TrimEnd('/') is ['/', .. var provider]
        && provider.Length > 0
        && !provider.Contains('/');
}
