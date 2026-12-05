#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CacheDirectives {
    pub(crate) immutable: bool,
    pub(crate) no_store: bool,
}

impl CacheDirectives {
    pub(crate) fn of(header: Option<&str>) -> Self {
        let mut directives = Self::default();

        for directive in header.unwrap_or_default().split(',') {
            let name = directive.split('=').next().unwrap_or_default().trim();

            if name.eq_ignore_ascii_case("immutable") {
                directives.immutable = true;
            } else if name.eq_ignore_ascii_case("no-store") {
                directives.no_store = true;
            }
        }

        directives
    }
}
