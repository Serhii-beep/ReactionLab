using ReactionLab.Gateway.Sessions;

namespace ReactionLab.Gateway.Forwarding;

internal static class CsrfHeaderRequirement
{
    private const string HeaderName = "X-CSRF";
    private const string HeaderValue = "1";

    public static IApplicationBuilder UseCsrfHeaderRequirement(this IApplicationBuilder app) => app.Use(RequireHeaderAsync);

    private static Task RequireHeaderAsync(HttpContext httpContext, Func<Task> next)
    {
        var request = httpContext.Request;

        if (HttpMethods.IsGet(request.Method)
            || HttpMethods.IsHead(request.Method)
            || HttpMethods.IsOptions(request.Method)
            || request.Headers[HeaderName] == HeaderValue)
        {
            return next();
        }

        return GatewayResults.Failure(httpContext, SessionErrors.CsrfHeaderRequired).ExecuteAsync(httpContext);
    }
}
