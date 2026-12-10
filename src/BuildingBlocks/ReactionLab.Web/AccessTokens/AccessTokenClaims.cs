using System.Security.Claims;
using Microsoft.IdentityModel.JsonWebTokens;

namespace ReactionLab.Web.AccessTokens;

public static class AccessTokenClaims
{
    public static Guid GetAccountId(this ClaimsPrincipal principal) =>
        Guid.TryParse(principal.FindFirstValue(JwtRegisteredClaimNames.Sub), out var accountId)
            ? accountId
            : throw new InvalidOperationException("The access token carries no account id.");
}
