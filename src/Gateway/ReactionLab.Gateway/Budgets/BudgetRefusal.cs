namespace ReactionLab.Gateway.Budgets;

internal readonly record struct BudgetRefusal(RequestBudget Budget, TimeSpan RetryAfter);
