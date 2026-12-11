using System.Diagnostics;
using OpenTelemetry;
using ReactionLab.Gateway;
using ReactionLab.Gateway.Budgets;
using ReactionLab.Gateway.Forwarding;
using ReactionLab.Gateway.Sessions;
using ReactionLab.Gateway.Tracing;
using ReactionLab.ServiceDefaults;
using ReactionLab.Web;

DistributedContextPropagator.Current = new OutgoingTraceContextPropagator();
Sdk.SetDefaultTextMapPropagator(new OutgoingTextMapPropagator());

var builder = WebApplication.CreateBuilder(args);

builder.AddServiceDefaults();
builder.AddSessions();

builder.Services.AddErrorContract();
builder.Services.AddRateLimiter(ClientAddressCeiling.Configure);
builder.Services.AddRequestBudgets();
builder.Services.AddReverseProxy()
    .LoadFromConfig(builder.Configuration.GetSection("ReverseProxy"))
    .AddServiceDiscoveryDestinationResolver()
    .AddTransforms<ResponseFollowUps>();

builder.WebHost.ConfigureKestrel(options => options.Limits.MaxRequestBodySize = 64 * 1024);

var app = builder.Build();

app.UseForwardedHeaders();
app.UseErrorContract();

app.UseHttpsRedirection();
app.UseRateLimiter();
app.UseCsrfHeaderRequirement();
app.UseSignInBudget();
app.UseAuthentication();

app.MapDefaultEndpoints();
app.MapSessionEndpoints();
app.MapReverseProxy(proxy =>
{
    proxy.UseSessionForwarding();
    proxy.UseSessionAffinity();
    proxy.UseLoadBalancing();
    proxy.UsePassiveHealthChecks();
});

await app.RunAsync();
