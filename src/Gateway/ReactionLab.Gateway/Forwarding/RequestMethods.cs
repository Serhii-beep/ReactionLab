namespace ReactionLab.Gateway.Forwarding;

internal static class RequestMethods
{
    public static bool IsRead(this HttpRequest request) =>
        HttpMethods.IsGet(request.Method)
        || HttpMethods.IsHead(request.Method)
        || HttpMethods.IsOptions(request.Method);
}
