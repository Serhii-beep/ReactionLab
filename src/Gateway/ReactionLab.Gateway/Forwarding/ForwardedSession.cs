using ReactionLab.Gateway.Sessions;

namespace ReactionLab.Gateway.Forwarding;

internal sealed record ForwardedSession(string SessionId, GatewaySession Session);
