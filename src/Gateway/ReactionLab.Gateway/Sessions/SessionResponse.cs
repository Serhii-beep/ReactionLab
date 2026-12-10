namespace ReactionLab.Gateway.Sessions;

internal sealed record SessionResponse(
    string AccountId,
    string? DisplayName,
    string? Locale,
    DateTimeOffset? SignedInAt,
    IReadOnlyList<string> PlatformRoles,
    string? OrganizationId,
    IReadOnlyList<string> SchoolRoles);
