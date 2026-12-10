using System.Globalization;
using System.Security.Claims;
using OpenIddict.Abstractions;
using static OpenIddict.Abstractions.OpenIddictConstants;

namespace ReactionLab.Gateway.Sessions;

internal sealed record GatewaySession
{
    private const string PlatformRoleClaimType = "platform_role";
    private const string OrganizationIdClaimType = "organization_id";
    private const string SchoolRoleClaimType = "school_role";
    private const string SessionIdClaimType = "sid";

    public required string AccountId { get; init; }

    public required string IdentitySessionId { get; init; }

    public string? DisplayName { get; init; }

    public string? Locale { get; init; }

    public DateTimeOffset? SignedInAt { get; init; }

    public IReadOnlyList<string> AuthenticationMethods { get; init; } = [];

    public IReadOnlyList<string> PlatformRoles { get; init; } = [];

    public string? OrganizationId { get; init; }

    public IReadOnlyList<string> SchoolRoles { get; init; } = [];

    public required string AccessToken { get; init; }

    public required DateTimeOffset AccessTokenReceivedAt { get; init; }

    public required DateTimeOffset AccessTokenExpiresAt { get; init; }

    public required string RefreshToken { get; init; }

    public long Version { get; init; } = 1;

    public static GatewaySession? Describe(
        ClaimsPrincipal identityToken,
        string? accessToken,
        DateTimeOffset? accessTokenExpiresAt,
        string? refreshToken,
        DateTimeOffset receivedAt)
    {
        if (identityToken.GetClaim(Claims.Subject) is not { Length: > 0 } accountId
            || identityToken.GetClaim(SessionIdClaimType) is not { Length: > 0 } identitySessionId
            || accessToken is not { Length: > 0 }
            || accessTokenExpiresAt is not { } expiresAt
            || refreshToken is not { Length: > 0 })
        {
            return null;
        }

        return new GatewaySession
        {
            AccountId = accountId,
            IdentitySessionId = identitySessionId,
            DisplayName = identityToken.GetClaim(Claims.Name),
            Locale = identityToken.GetClaim(Claims.Locale),
            SignedInAt = long.TryParse(
                identityToken.GetClaim(Claims.AuthenticationTime),
                NumberStyles.None,
                CultureInfo.InvariantCulture,
                out var signedInAt)
                ? DateTimeOffset.FromUnixTimeSeconds(signedInAt)
                : null,
            AuthenticationMethods = [.. identityToken.GetClaims(Claims.AuthenticationMethodReference)],
            PlatformRoles = [.. identityToken.GetClaims(PlatformRoleClaimType)],
            OrganizationId = identityToken.GetClaim(OrganizationIdClaimType),
            SchoolRoles = [.. identityToken.GetClaims(SchoolRoleClaimType)],
            AccessToken = accessToken,
            AccessTokenReceivedAt = receivedAt,
            AccessTokenExpiresAt = expiresAt,
            RefreshToken = refreshToken
        };
    }

    public bool IsSameSession(GatewaySession other) =>
        other.AccountId == AccountId && other.IdentitySessionId == IdentitySessionId;
}
