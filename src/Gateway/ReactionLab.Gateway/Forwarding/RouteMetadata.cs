using Yarp.ReverseProxy.Configuration;

namespace ReactionLab.Gateway.Forwarding;

internal static class RouteMetadata
{
    private static readonly (string Name, string Value) SessionForwarded = ("Session", "Forwarded");
    private static readonly (string Name, string Value) ChangesLimited = ("Changes", "Limited");
    private static readonly (string Name, string Value) RegistrationsBudget = ("Budget", "Registrations");
    private static readonly (string Name, string Value) NoBudget = ("Budget", "None");

    private static readonly (string Name, string Value)[] Known =
        [SessionForwarded, ChangesLimited, RegistrationsBudget, NoBudget];

    public static bool ForwardsSession(this RouteConfig route) => route.Has(SessionForwarded);

    public static bool LimitsChanges(this RouteConfig route) => route.Has(ChangesLimited);

    public static bool SpendsRegistrations(this RouteConfig route) => route.Has(RegistrationsBudget);

    public static bool SpendsNothing(this RouteConfig route) => route.Has(NoBudget);

    public static IEnumerable<string> FindUnknownMetadata(this RouteConfig route) =>
        (route.Metadata ?? new Dictionary<string, string>())
            .Where(entry => !Known.Contains((entry.Key, entry.Value)))
            .Select(entry => $"{entry.Key}: {entry.Value}");

    private static bool Has(this RouteConfig route, (string Name, string Value) metadata) =>
        route.Metadata?.GetValueOrDefault(metadata.Name) == metadata.Value;
}
