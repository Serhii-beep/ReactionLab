using Microsoft.AspNetCore.Authentication.JwtBearer;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.Extensions.Hosting;

namespace ReactionLab.Web.AccessTokens;

public static class AccessTokenValidation
{
    private const string IssuerKey = "OpenId:Issuer";
    private const string AccessTokenType = "at+jwt";
    private const string IdentityClientName = "identity-configuration";

    private static readonly TimeSpan IdentityTimeout = TimeSpan.FromSeconds(5);
    private static readonly TimeSpan MaximumClockSkew = TimeSpan.FromSeconds(30);

    public static IHostApplicationBuilder AddAccessTokenValidation(
        this IHostApplicationBuilder builder,
        string audience)
    {
        var issuer = Uri.TryCreate(builder.Configuration[IssuerKey], UriKind.Absolute, out var uri)
            ? uri.AbsoluteUri
            : throw new InvalidOperationException($"'{IssuerKey}' must be an absolute URI.");

        builder.Services.AddHttpClient(IdentityClientName, client => client.Timeout = IdentityTimeout);
        builder.Services.AddScoped<AccessTokenEvents>();
        builder.Services.AddAuthentication(JwtBearerDefaults.AuthenticationScheme).AddJwtBearer();
        builder.Services.AddOptions<JwtBearerOptions>(JwtBearerDefaults.AuthenticationScheme)
            .Configure<IHttpClientFactory>((options, clients) =>
            {
                options.ConfigurationManager =
                    new IdentityConfigurationManager(clients.CreateClient(IdentityClientName));
                options.EventsType = typeof(AccessTokenEvents);
                options.MapInboundClaims = false;
                options.TokenValidationParameters.ValidTypes = [AccessTokenType];
                options.TokenValidationParameters.ValidIssuer = issuer;
                options.TokenValidationParameters.ValidAudience = audience;
                options.TokenValidationParameters.ClockSkew = MaximumClockSkew;
            });

        builder.Services.AddAuthorization();

        return builder;
    }
}
