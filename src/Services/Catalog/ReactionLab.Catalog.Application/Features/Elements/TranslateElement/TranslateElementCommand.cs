namespace ReactionLab.Catalog.Application.Features.Elements.TranslateElement;

public sealed record TranslateElementCommand(
    Guid EditorId,
    Guid ElementId,
    string Locale,
    string? Name,
    string? DiscoveryInfo,
    IReadOnlyList<string>? InterestingFacts);
