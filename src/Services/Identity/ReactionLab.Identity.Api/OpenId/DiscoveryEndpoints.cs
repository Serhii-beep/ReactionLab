using OpenIddict.Server;
using static OpenIddict.Server.OpenIddictServerEvents;

namespace ReactionLab.Identity.Api.OpenId;

internal static class DiscoveryEndpoints
{
    public static OpenIddictServerHandlerDescriptor Attach(Uri backchannelAddress) =>
        OpenIddictServerHandlerDescriptor.CreateBuilder<HandleConfigurationRequestContext>()
            .UseInlineHandler(context =>
            {
                var issuer = context.Issuer
                    ?? throw new InvalidOperationException("The discovery document has no issuer.");

                context.AuthorizationEndpoint = MoveTo(issuer, context.AuthorizationEndpoint);
                context.EndSessionEndpoint = MoveTo(issuer, context.EndSessionEndpoint);
                context.TokenEndpoint = MoveTo(backchannelAddress, context.TokenEndpoint);
                context.PushedAuthorizationEndpoint = MoveTo(backchannelAddress, context.PushedAuthorizationEndpoint);
                context.RevocationEndpoint = MoveTo(backchannelAddress, context.RevocationEndpoint);
                context.JsonWebKeySetEndpoint = MoveTo(backchannelAddress, context.JsonWebKeySetEndpoint);

                return ValueTask.CompletedTask;
            })
            .SetOrder(OpenIddictServerHandlers.Discovery.AttachEndpoints.Descriptor.Order + 500)
            .SetType(OpenIddictServerHandlerType.Custom)
            .Build();

    private static Uri? MoveTo(Uri address, Uri? endpoint) =>
        endpoint is null ? null : new Uri(address, endpoint.AbsolutePath);
}
