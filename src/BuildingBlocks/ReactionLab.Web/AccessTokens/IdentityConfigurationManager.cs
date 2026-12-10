using Microsoft.IdentityModel.Protocols;
using Microsoft.IdentityModel.Protocols.OpenIdConnect;

namespace ReactionLab.Web.AccessTokens;

internal sealed class IdentityConfigurationManager : ConfigurationManager<OpenIdConnectConfiguration>
{
    private const string ConfigurationAddress = "https://identity/.well-known/openid-configuration";

    private readonly Lock _gate = new();
    private Task<OpenIdConnectConfiguration>? _reading;

    public IdentityConfigurationManager(HttpClient client)
        : base(ConfigurationAddress, new OpenIdConnectConfigurationRetriever(), new HttpDocumentRetriever(client))
    {
        RefreshInterval = MinimumRefreshInterval;
    }

    public override Task<OpenIdConnectConfiguration> GetConfigurationAsync(CancellationToken cancel)
    {
        lock (_gate)
        {
            if (_reading is null || _reading.IsCompleted)
            {
                _reading = base.GetConfigurationAsync(CancellationToken.None);
            }

            return _reading.WaitAsync(cancel);
        }
    }
}
