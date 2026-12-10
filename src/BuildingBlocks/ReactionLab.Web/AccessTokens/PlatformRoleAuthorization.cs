using Microsoft.AspNetCore.Builder;

namespace ReactionLab.Web.AccessTokens;

public static class PlatformRoleAuthorization
{
    public static TBuilder RequirePlatformRole<TBuilder>(this TBuilder builder, string role)
        where TBuilder : IEndpointConventionBuilder =>
        builder.RequireAuthorization(policy => policy
            .RequireAuthenticatedUser()
            .RequireClaim(AccessTokenClaimTypes.PlatformRole, role));
}
