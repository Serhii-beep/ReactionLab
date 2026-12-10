using System.Buffers.Text;
using System.Security.Cryptography;

namespace ReactionLab.Gateway.Sessions;

internal static class SessionCookie
{
    public const string Name = "__Host-session";

    private const int SessionIdBytes = 32;

    private static readonly int SessionIdLength = Base64Url.GetEncodedLength(SessionIdBytes);
    private static readonly TimeSpan PersistentLifetime = TimeSpan.FromDays(30);

    public static string NewSessionId() => Base64Url.EncodeToString(RandomNumberGenerator.GetBytes(SessionIdBytes));

    public static string? Read(HttpRequest request) =>
        request.Cookies.TryGetValue(Name, out var sessionId)
            && sessionId.Length == SessionIdLength
            && Base64Url.IsValid(sessionId)
                ? sessionId
                : null;

    public static void Write(HttpResponse response, string sessionId, DateTimeOffset now) =>
        response.Cookies.Append(Name, sessionId, Options(now + PersistentLifetime));

    public static void Delete(HttpResponse response) => response.Cookies.Delete(Name, Options(expires: null));

    private static CookieOptions Options(DateTimeOffset? expires) =>
        new()
        {
            HttpOnly = true,
            Secure = true,
            SameSite = SameSiteMode.Lax,
            Path = "/",
            IsEssential = true,
            Expires = expires
        };
}
