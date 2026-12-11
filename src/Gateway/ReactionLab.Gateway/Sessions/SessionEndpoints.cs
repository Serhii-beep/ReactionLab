using System.Globalization;
using Microsoft.AspNetCore.Authentication;
using Microsoft.AspNetCore.Http.HttpResults;
using OpenIddict.Client.AspNetCore;
using ReactionLab.Gateway.Budgets;
using static OpenIddict.Abstractions.OpenIddictConstants;

namespace ReactionLab.Gateway.Sessions;

internal static class SessionEndpoints
{
    public const string SignInPath = SessionPath + "/sign-in";

    private const string SessionPath = "/api/v1/session";
    private const string DefaultReturnUrl = "/";
    private const int MaximumReturnUrlLength = 512;

    public static IEndpointRouteBuilder MapSessionEndpoints(this IEndpointRouteBuilder app)
    {
        app.MapGet(SessionPath, GetSessionAsync);
        app.MapGet(SignInPath, StartSignInAsync);
        app.MapGet(IdentityClient.RedirectionPath, CompleteSignInAsync);
        app.MapDelete(SessionPath, SignOutAsync);

        return app;
    }

    private static async Task<IResult> GetSessionAsync(HttpContext httpContext, SessionTokens tokens)
    {
        if (SessionCookie.Read(httpContext.Request) is not { } sessionId)
        {
            return GatewayResults.Failure(httpContext, SessionErrors.Required);
        }

        SessionAccess access;

        try
        {
            access = await tokens.GetAccessAsync(sessionId, httpContext.RequestAborted);
        }
        catch (Exception ex) when (SessionStore.IsUnreachable(ex))
        {
            return GatewayResults.Unavailable(httpContext);
        }

        if (access.Session is not { } session)
        {
            return GatewayResults.Failure(httpContext, SessionErrors.Ended);
        }

        httpContext.Response.Headers.CacheControl = "no-store";

        return Results.Ok(new SessionResponse(
            session.AccountId,
            session.DisplayName,
            session.Locale,
            session.SignedInAt,
            session.PlatformRoles,
            session.OrganizationId,
            session.SchoolRoles));
    }

    private static async Task<IResult> StartSignInAsync(
        HttpContext httpContext,
        string? returnUrl,
        string? prompt,
        int? maxAge)
    {
        var target = string.IsNullOrEmpty(returnUrl) ? DefaultReturnUrl : returnUrl;

        if (!IsLocal(target))
        {
            return GatewayResults.Failure(httpContext, SessionErrors.ReturnUrlInvalid);
        }

        if (prompt is not (null or PromptValues.Login))
        {
            return GatewayResults.Failure(httpContext, SessionErrors.PromptInvalid);
        }

        if (maxAge < 0)
        {
            return GatewayResults.Failure(httpContext, SessionErrors.MaxAgeInvalid);
        }

        foreach (var cookie in httpContext.Request.Cookies.Keys.Where(IdentityClient.IsCorrelationCookie))
        {
            httpContext.Response.Cookies.Delete(cookie, IdentityClient.CorrelationCookieOptions);
        }

        var properties = new AuthenticationProperties(
            new Dictionary<string, string?>
            {
                [OpenIddictClientAspNetCoreConstants.Properties.RegistrationId] = IdentityClient.RegistrationId
            })
        {
            RedirectUri = target
        };

        if (prompt is not null)
        {
            properties.SetParameter(Parameters.Prompt, prompt);
        }

        if (maxAge is { } seconds)
        {
            properties.SetParameter(Parameters.MaxAge, (long)seconds);
        }

        try
        {
            await httpContext.ChallengeAsync(OpenIddictClientAspNetCoreDefaults.AuthenticationScheme, properties);
        }
        catch (Exception ex) when (SessionStore.IsUnreachable(ex))
        {
            return GatewayResults.Unavailable(httpContext);
        }

        return Results.Empty;
    }

    private static async Task<IResult> CompleteSignInAsync(
        HttpContext httpContext,
        SessionStore sessions,
        SessionTokens tokens,
        DeviceCookie deviceCookie,
        TimeProvider timeProvider,
        ILoggerFactory loggerFactory)
    {
        var result = await httpContext.AuthenticateAsync(OpenIddictClientAspNetCoreDefaults.AuthenticationScheme);
        var returnUrl = result.Properties?.RedirectUri is { } redirectUri && IsLocal(redirectUri)
            ? redirectUri
            : DefaultReturnUrl;
        var logger = loggerFactory.CreateLogger(typeof(SessionEndpoints));

        var session = result is { Succeeded: true, Principal: { } principal, Properties: { } properties }
            ? GatewaySession.Describe(
                principal,
                properties.GetTokenValue(OpenIddictClientAspNetCoreConstants.Tokens.BackchannelAccessToken),
                ReadDate(properties.GetTokenValue(
                    OpenIddictClientAspNetCoreConstants.Tokens.BackchannelAccessTokenExpirationDate)),
                properties.GetTokenValue(OpenIddictClientAspNetCoreConstants.Tokens.RefreshToken),
                timeProvider.GetUtcNow())
            : null;

        if (session is null)
        {
            logger.LogInformation(
                "A sign-in returned without a session: {Error} {ErrorDescription}",
                ReadItem(result.Properties, OpenIddictClientAspNetCoreConstants.Properties.Error),
                ReadItem(result.Properties, OpenIddictClientAspNetCoreConstants.Properties.ErrorDescription));

            return Results.Redirect(returnUrl);
        }

        if (SessionCookie.Read(httpContext.Request) is { } previousSessionId)
        {
            await tokens.EndAsync(previousSessionId);
        }

        try
        {
            deviceCookie.Write(httpContext.Response, session.AccountId);
            SessionCookie.Write(httpContext.Response, await sessions.CreateAsync(session), timeProvider.GetUtcNow());
        }
        catch (Exception ex) when (SessionStore.IsUnreachable(ex))
        {
            logger.LogWarning(ex, "Session {SessionId} couldn't be stored.", session.IdentitySessionId);

            await tokens.RevokeAsync(session);

            return GatewayResults.Unavailable(httpContext);
        }

        logger.LogInformation(
            "Account {AccountId} signed in with session {SessionId}.",
            session.AccountId,
            session.IdentitySessionId);

        return Results.Redirect(returnUrl);
    }

    private static async Task<IResult> SignOutAsync(HttpContext httpContext, SessionTokens tokens)
    {
        if (SessionCookie.Read(httpContext.Request) is { } sessionId)
        {
            await tokens.EndAsync(sessionId);
        }

        SessionCookie.Delete(httpContext.Response);

        return Results.NoContent();
    }

    private static bool IsLocal(string returnUrl) =>
        returnUrl is ['/', ..]
        && returnUrl.Length <= MaximumReturnUrlLength
        && returnUrl.All(character => character is > ' ' and < '\u007f')
        && RedirectHttpResult.IsLocalUrl(returnUrl);

    private static string? ReadItem(AuthenticationProperties? properties, string key) =>
        properties is not null && properties.Items.TryGetValue(key, out var value) ? value : null;

    private static DateTimeOffset? ReadDate(string? value) =>
        DateTimeOffset.TryParse(value, CultureInfo.InvariantCulture, DateTimeStyles.RoundtripKind, out var date)
            ? date
            : null;
}
