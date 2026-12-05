use zbus::blocking::Connection;
use zbus::zvariant::OwnedValue;

pub(crate) struct PortalTheme;

impl PortalTheme {
    const DESTINATION: &str = "org.freedesktop.portal.Desktop";
    const PATH: &str = "/org/freedesktop/portal/desktop";
    const INTERFACE: &str = "org.freedesktop.portal.Settings";
    const NAMESPACE: &str = "org.freedesktop.appearance";
    const KEY: &str = "color-scheme";
    const PREFERS_DARK: u32 = 1;
    const PREFERS_LIGHT: u32 = 2;

    pub(crate) fn prefers_dark() -> Option<bool> {
        let connection = Connection::session().ok()?;
        let scheme = Self::read_one(&connection).or_else(|| Self::read_nested(&connection))?;

        match scheme {
            Self::PREFERS_DARK => Some(true),
            Self::PREFERS_LIGHT => Some(false),
            _ => None,
        }
    }

    fn read_one(connection: &Connection) -> Option<u32> {
        let reply = connection
            .call_method(
                Some(Self::DESTINATION),
                Self::PATH,
                Some(Self::INTERFACE),
                "ReadOne",
                &(Self::NAMESPACE, Self::KEY),
            )
            .ok()?;
        let value: OwnedValue = reply.body().deserialize().ok()?;

        u32::try_from(value).ok()
    }

    fn read_nested(connection: &Connection) -> Option<u32> {
        let reply = connection
            .call_method(
                Some(Self::DESTINATION),
                Self::PATH,
                Some(Self::INTERFACE),
                "Read",
                &(Self::NAMESPACE, Self::KEY),
            )
            .ok()?;
        let outer: OwnedValue = reply.body().deserialize().ok()?;
        let inner = OwnedValue::try_from(outer).ok()?;

        u32::try_from(inner).ok()
    }
}
