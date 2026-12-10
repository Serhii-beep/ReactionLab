using OpenTelemetry.Context.Propagation;

namespace ReactionLab.Gateway.Tracing;

internal sealed class OutgoingTextMapPropagator : TextMapPropagator
{
    private readonly TextMapPropagator _default =
        new CompositeTextMapPropagator([new TraceContextPropagator(), new BaggagePropagator()]);

    public override ISet<string>? Fields => _default.Fields;

    public override PropagationContext Extract<T>(
        PropagationContext context,
        T carrier,
        Func<T, string, IEnumerable<string>?> getter) =>
        context;

    public override void Inject<T>(PropagationContext context, T carrier, Action<T, string, string> setter) =>
        _default.Inject(context, carrier, setter);
}
