namespace ReactionLab.Gateway.Budgets;

internal sealed record RequestBudget(string Name, int RequestsAtOnce, double RequestsPerSecond)
{
    public static readonly RequestBudget Session = new("session", 200, 20);
    public static readonly RequestBudget SessionChanges = new("session-changes", 15, 0.25);
    public static readonly RequestBudget Account = new("account", 400, 40);
    public static readonly RequestBudget AccountChanges = new("account-changes", 30, 0.5);
    public static readonly RequestBudget SignInSteps = new("sign-in", 2400, 800);
    public static readonly RequestBudget PasswordChecks = new("password-check", 300, 100);
    public static readonly RequestBudget Registrations = new("registration", 200, 1);
    public static readonly RequestBudget Device = new("device", 60, 1);
    public static readonly RequestBudget NetworkDevices = new("network-devices", 600, 100);

    public TimeSpan Interval { get; } = TimeSpan.FromSeconds(1 / RequestsPerSecond);
}
