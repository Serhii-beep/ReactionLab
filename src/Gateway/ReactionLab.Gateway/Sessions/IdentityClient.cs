using Microsoft.AspNetCore;
using OpenIddict.Client;
using OpenIddict.Client.AspNetCore;
using static OpenIddict.Abstractions.OpenIddictConstants;

namespace ReactionLab.Gateway.Sessions;

internal static class IdentityClient
{
    public const string RegistrationId = "identity";
    public const string RedirectionPath = "/signin-oidc";

    private const string IssuerKey = "OpenId:Issuer";
    private const string ClientSecretKey = "OpenId:ClientSecret";
    private const string ClientId = "gateway";
    private const string ApiScope = "api";
    private const string CorrelationCookieName = "__Host-session-correlation";

    private static readonly Uri ConfigurationEndpoint = new("https://identity/.well-known/openid-configuration");
    private static readonly TimeSpan SignInLifetime = TimeSpan.FromMinutes(10);

    public static CookieOptions CorrelationCookieOptions { get; } = new()
    {
        HttpOnly = true,
        Secure = true,
        SameSite = SameSiteMode.Lax,
        Path = "/"
    };

    public static bool IsCorrelationCookie(string name) =>
        name.StartsWith(CorrelationCookieName, StringComparison.Ordinal);

    public static IServiceCollection AddIdentityClient(this IServiceCollection services, IConfiguration configuration)
    {
        var issuer = Uri.TryCreate(configuration[IssuerKey], UriKind.Absolute, out var configuredIssuer)
            ? configuredIssuer
            : throw new InvalidOperationException($"'{IssuerKey}' must be an absolute URI.");
        var clientSecret = configuration[ClientSecretKey] is { Length: > 0 } configuredSecret
            ? configuredSecret
            : throw new InvalidOperationException($"'{ClientSecretKey}' is not configured.");

        services.AddOpenIddict()
            .AddClient(client =>
            {
                client.AllowAuthorizationCodeFlow()
                    .AllowRefreshTokenFlow()
                    .DisableTokenStorage()
                    .SetStateTokenLifetime(SignInLifetime);

                client.AddEphemeralEncryptionKey()
                    .AddEphemeralSigningKey()
                    .UseDataProtection();

                client.UseAspNetCore()
                    .EnableRedirectionEndpointPassthrough()
                    .EnableErrorPassthrough()
                    .Configure(options =>
                    {
                        options.CookieBuilder.Name = CorrelationCookieName;
                        options.CookieBuilder.SameSite = SameSiteMode.Lax;
                    });

                client.UseSystemNetHttp()
                    .Configure(options => options.HttpResiliencePipeline = null);

                client.SetRedirectionEndpointUris(RedirectionPath);

                client.AddEventHandler<OpenIddictClientEvents.ProcessErrorContext>(handler => handler
                    .UseInlineHandler(AnswerUnavailableAsync)
                    .SetOrder(OpenIddictClientAspNetCoreHandlers
                        .AttachHttpResponseCode<OpenIddictClientEvents.ProcessErrorContext>.Descriptor.Order - 1_000)
                    .SetType(OpenIddictClientHandlerType.Custom));

                client.AddRegistration(new OpenIddictClientRegistration
                {
                    RegistrationId = RegistrationId,
                    Issuer = issuer,
                    ConfigurationEndpoint = ConfigurationEndpoint,
                    ClientId = ClientId,
                    ClientSecret = clientSecret,
                    RedirectUri = new Uri(issuer, RedirectionPath),
                    ResponseModes = { ResponseModes.Query },
                    Scopes = { Scopes.Profile, Scopes.OfflineAccess, ApiScope }
                });
            });

        return services;
    }

    private static async ValueTask AnswerUnavailableAsync(OpenIddictClientEvents.ProcessErrorContext context)
    {
        if (context.EndpointType is not OpenIddictClientEndpointType.Unknown
            || context.Error is not (Errors.ServerError or Errors.TemporarilyUnavailable)
            || context.Transaction.GetHttpRequest()?.HttpContext is not { } httpContext)
        {
            return;
        }

        await GatewayResults.Unavailable(httpContext).ExecuteAsync(httpContext);

        context.HandleRequest();
    }
}
