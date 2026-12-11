using Microsoft.AspNetCore.DataProtection;
using Microsoft.AspNetCore.DataProtection.KeyManagement;
using Microsoft.Extensions.DependencyInjection;

namespace ReactionLab.Web.KeyRings;

public static class KeyRingExtensions
{
    public static IDataProtectionBuilder ShareKeyRingReads(this IDataProtectionBuilder builder)
    {
        builder.Services.PostConfigure<KeyManagementOptions>(options =>
        {
            if (options.XmlRepository is { } keyRing)
            {
                options.XmlRepository = new RecentKeyRing(keyRing);
            }
        });

        return builder;
    }
}
