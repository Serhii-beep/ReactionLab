use cosmic_text::{FontSystem, SwashCache, fontdb};

pub struct FontLibrary {
    pub(crate) system: FontSystem,
    pub(crate) swash: SwashCache,
}

impl Default for FontLibrary {
    fn default() -> Self {
        let mut database = fontdb::Database::new();

        for font in Self::FONTS {
            database.load_font_data(font.to_vec());
        }

        database.load_system_fonts();

        database.set_sans_serif_family(Self::SANS_FAMILY);
        database.set_monospace_family(Self::MONO_FAMILY);

        Self { system: FontSystem::new_with_locale_and_db("en-US".to_string(), database), swash: SwashCache::new() }
    }
}

impl FontLibrary {
    pub(crate) const SANS_FAMILY: &'static str = "Inter";
    pub(crate) const MONO_FAMILY: &'static str = "JetBrains Mono";
    const FONTS: [&'static [u8]; 5] = [
        include_bytes!("../assets/fonts/Inter-Regular.ttf"),
        include_bytes!("../assets/fonts/Inter-Medium.ttf"),
        include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
        include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
        include_bytes!("../assets/fonts/JetBrainsMono-Medium.ttf"),
    ];
}
