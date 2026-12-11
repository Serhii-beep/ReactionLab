using ReactionLab.SharedKernel;

namespace ReactionLab.Gateway.Sessions;

internal static class SessionErrors
{
    public static readonly Error Required = Error.Unauthorized(
        "Session.Required",
        "Sign in to continue.");

    public static readonly Error Ended = Error.Unauthorized(
        "Session.Ended",
        "This session has ended.");

    public static readonly Error ReturnUrlInvalid = Error.Validation(
        "Session.ReturnUrlInvalid",
        "The return address must be a path on this site.",
        "returnUrl");

    public static readonly Error PromptInvalid = Error.Validation(
        "Session.PromptInvalid",
        "The only prompt is login.",
        "prompt");

    public static readonly Error MaxAgeInvalid = Error.Validation(
        "Session.MaxAgeInvalid",
        "The maximum age is a number of seconds, 0 or more.",
        "maxAge");

    public static readonly Error CsrfHeaderRequired = Error.Forbidden(
        "Request.CsrfHeaderRequired",
        "A request that changes something needs the X-CSRF header.");

    public static readonly Error MadeInTheBackground = Error.Forbidden(
        "Request.MadeInTheBackground",
        "Another site's page or a prefetch can't make this request.");

}
