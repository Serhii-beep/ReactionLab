using ReactionLab.Gateway.Sessions;

namespace ReactionLab.Gateway.Budgets;

internal static class SignInBudgetRequirement
{
    public static IApplicationBuilder UseSignInBudget(this IApplicationBuilder app) => app.Use(SpendAsync);

    private static async Task SpendAsync(HttpContext httpContext, Func<Task> next)
    {
        if (IsSignInStep(httpContext.Request.Path)
            && await httpContext.RequestServices.GetRequiredService<BudgetGate>()
                .AdmitNetworkAsync(httpContext, RequestBudget.SignInSteps) is { } refusal)
        {
            await refusal.ExecuteAsync(httpContext);

            return;
        }

        await next();
    }

    private static bool IsSignInStep(PathString path) =>
        path.StartsWithSegments(SessionEndpoints.SignInPath) || path.StartsWithSegments(IdentityClient.RedirectionPath);
}
