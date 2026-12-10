using System.Globalization;
using Microsoft.AspNetCore.Authentication.JwtBearer;
using Microsoft.AspNetCore.Http;
using Microsoft.Extensions.Logging;
using Microsoft.IdentityModel.Tokens;

namespace ReactionLab.Web.AccessTokens;

internal sealed class AccessTokenEvents(ILogger<AccessTokenEvents> logger) : JwtBearerEvents
{
    private const int RetryAfterSeconds = 1;

    public override Task Challenge(JwtBearerChallengeContext context)
    {
        if (context.AuthenticateFailure is SecurityTokenSignatureKeyNotFoundException failure)
        {
            logger.LogWarning(failure, "An access token couldn't be checked, because its signing key isn't known yet.");

            context.Response.StatusCode = StatusCodes.Status503ServiceUnavailable;
            context.Response.Headers.RetryAfter = RetryAfterSeconds.ToString(CultureInfo.InvariantCulture);
            context.Response.Headers.CacheControl = "no-store";
            context.HandleResponse();
        }

        return Task.CompletedTask;
    }
}
