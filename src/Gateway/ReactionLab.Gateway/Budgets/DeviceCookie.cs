using System.Security.Cryptography;
using Microsoft.AspNetCore.DataProtection;

namespace ReactionLab.Gateway.Budgets;

internal sealed class DeviceCookie(IDataProtectionProvider dataProtection)
{
    private const string Name = "__Host-device";
    private const string ProtectionPurpose = "ReactionLab.Gateway.Device.v1";

    private static readonly TimeSpan Lifetime = TimeSpan.FromDays(180);

    private readonly ITimeLimitedDataProtector _protector =
        dataProtection.CreateProtector(ProtectionPurpose).ToTimeLimitedDataProtector();

    public string? ReadAccountId(HttpRequest request)
    {
        if (!request.Cookies.TryGetValue(Name, out var protectedAccountId))
        {
            return null;
        }

        try
        {
            return _protector.Unprotect(protectedAccountId);
        }
        catch (CryptographicException)
        {
            return null;
        }
    }

    public void Write(HttpResponse response, string accountId) =>
        response.Cookies.Append(
            Name,
            _protector.Protect(accountId, Lifetime),
            new CookieOptions
            {
                HttpOnly = true,
                Secure = true,
                SameSite = SameSiteMode.Lax,
                Path = "/",
                IsEssential = true,
                MaxAge = Lifetime
            });
}
