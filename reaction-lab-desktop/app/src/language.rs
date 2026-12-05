#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Language {
    English,
    Ukrainian,
}

impl Language {
    pub(crate) const ALL: [Self; 2] = [Self::English, Self::Ukrainian];

    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Ukrainian => "uk",
        }
    }

    pub(crate) fn native_name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Ukrainian => "Українська",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|language| language.code() == code)
    }

    pub(crate) fn of_system() -> Self {
        sys_locale::get_locales()
            .find_map(|locale| {
                let primary = locale.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase();

                Self::from_code(&primary)
            })
            .unwrap_or(Self::English)
    }
}
