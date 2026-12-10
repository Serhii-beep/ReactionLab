using System.Globalization;
using ReactionLab.SharedKernel;
using ReactionLab.Web;

namespace ReactionLab.Gateway.Sessions;

internal static class GatewayResults
{
    private const int RetryAfterSeconds = 1;

    public static IResult Unavailable(HttpContext httpContext)
    {
        httpContext.Response.Headers.RetryAfter = RetryAfterSeconds.ToString(CultureInfo.InvariantCulture);
        httpContext.Response.Headers.CacheControl = "no-store";

        return Results.Problem(statusCode: StatusCodes.Status503ServiceUnavailable);
    }

    public static IResult Failure(HttpContext httpContext, Error error)
    {
        httpContext.Response.Headers.CacheControl = "no-store";

        return Result.Failure(error).ToHttpResult();
    }
}
