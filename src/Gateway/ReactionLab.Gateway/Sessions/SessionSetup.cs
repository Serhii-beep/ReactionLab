using Azure.Storage.Blobs;
using Microsoft.AspNetCore.DataProtection;
using Microsoft.Extensions.DependencyInjection.Extensions;
using ReactionLab.Web.KeyRings;

namespace ReactionLab.Gateway.Sessions;

internal static class SessionSetup
{
    private const string SessionStoreConnectionName = "cache";
    private const string KeyRingContainerName = "gateway-key-ring";
    private const string KeyRingBlobName = "keys.xml";
    private const string KeyRingApplicationName = "ReactionLab.Gateway";

    public static IHostApplicationBuilder AddSessions(this IHostApplicationBuilder builder)
    {
        builder.AddRedisClient(SessionStoreConnectionName, settings => settings.DisableAutoActivation = false);
        builder.AddAzureBlobContainerClient(KeyRingContainerName);

        builder.Services.AddDataProtection()
            .SetApplicationName(KeyRingApplicationName)
            .PersistKeysToAzureBlobStorage(services =>
                services.GetRequiredService<BlobContainerClient>().GetBlobClient(KeyRingBlobName))
            .ShareKeyRingReads();

        builder.Services.AddIdentityClient(builder.Configuration);

        builder.Services.TryAddSingleton(TimeProvider.System);
        builder.Services.AddSingleton<SessionStore>();
        builder.Services.AddSingleton<SessionTokens>();

        return builder;
    }
}
