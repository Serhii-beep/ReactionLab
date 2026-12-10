namespace ReactionLab.Gateway.Sessions;

internal readonly record struct SessionAccess(SessionAccessStatus Status, GatewaySession? Session)
{
    public static SessionAccess Ended { get; } = new(SessionAccessStatus.Ended, null);

    public static SessionAccess Granted(GatewaySession session) => new(SessionAccessStatus.Granted, session);

    public static SessionAccess Unavailable(GatewaySession session) => new(SessionAccessStatus.Unavailable, session);
}
