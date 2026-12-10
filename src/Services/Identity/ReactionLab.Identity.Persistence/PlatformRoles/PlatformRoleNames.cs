using ReactionLab.Identity.Contracts;

namespace ReactionLab.Identity.Persistence.PlatformRoles;

public static class PlatformRoleNames
{
    public const string Admin = IdentityPlatformRoles.Admin;
    public const string Moderator = IdentityPlatformRoles.Moderator;
    public const string CatalogEditor = IdentityPlatformRoles.CatalogEditor;

    public static readonly IReadOnlyList<string> All = [Admin, Moderator, CatalogEditor];

    public static bool IsKnown(string role) => All.Contains(role, StringComparer.Ordinal);
}
