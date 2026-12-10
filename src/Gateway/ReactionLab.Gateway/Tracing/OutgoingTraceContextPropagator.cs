using System.Diagnostics;

namespace ReactionLab.Gateway.Tracing;

internal sealed class OutgoingTraceContextPropagator : DistributedContextPropagator
{
    private readonly DistributedContextPropagator _default = CreateDefaultPropagator();

    public override IReadOnlyCollection<string> Fields => _default.Fields;

    public override void Inject(Activity? activity, object? carrier, PropagatorSetterCallback? setter) =>
        _default.Inject(activity, carrier, setter);

    public override void ExtractTraceIdAndState(
        object? carrier,
        PropagatorGetterCallback? getter,
        out string? traceId,
        out string? traceState)
    {
        traceId = null;
        traceState = null;
    }

    public override IEnumerable<KeyValuePair<string, string?>>? ExtractBaggage(
        object? carrier,
        PropagatorGetterCallback? getter) =>
        null;
}
