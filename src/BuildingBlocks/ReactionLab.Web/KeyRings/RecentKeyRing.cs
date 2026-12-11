using System.Diagnostics;
using System.Xml.Linq;
using Microsoft.AspNetCore.DataProtection.Repositories;

namespace ReactionLab.Web.KeyRings;

internal sealed class RecentKeyRing(IXmlRepository keyRing) : IXmlRepository
{
    private static readonly TimeSpan RecentFor = TimeSpan.FromSeconds(5);

    private readonly Lock _reading = new();
    private Lazy<IReadOnlyCollection<XElement>>? _keys;
    private long _readAt;

    public IReadOnlyCollection<XElement> GetAllElements()
    {
        lock (_reading)
        {
            if (_keys is not null && Stopwatch.GetElapsedTime(_readAt) <= RecentFor)
            {
                return _keys.Value;
            }

            _keys = new Lazy<IReadOnlyCollection<XElement>>(keyRing.GetAllElements);

            try
            {
                return _keys.Value;
            }
            finally
            {
                _readAt = Stopwatch.GetTimestamp();
            }
        }
    }

    public void StoreElement(XElement element, string friendlyName)
    {
        lock (_reading)
        {
            keyRing.StoreElement(element, friendlyName);
            _keys = null;
        }
    }
}
