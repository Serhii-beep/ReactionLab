use icu_normalizer::ComposingNormalizerBorrowed;

pub(crate) struct SearchKey;

impl SearchKey {
    pub(crate) const MINIMUM_LENGTH: usize = 2;
    pub(crate) const MAXIMUM_LENGTH: usize = 100;

    pub(crate) fn of(text: &str) -> String {
        let normalizer = ComposingNormalizerBorrowed::new_nfc();
        let mut key = String::new();
        let mut pending_space = false;

        for character in normalizer.normalize(text).chars() {
            if Self::is_space(character) {
                pending_space = !key.is_empty();
                continue;
            }

            if pending_space {
                key.push(' ');
                pending_space = false;
            }

            if character == '\u{130}' {
                key.push(character);
            } else {
                key.extend(character.to_lowercase());
            }
        }

        normalizer.normalize(&key).into_owned()
    }

    pub(crate) fn term_of(text: &str) -> Option<String> {
        let key = Self::of(text);
        let term = if key.chars().count() > Self::MAXIMUM_LENGTH {
            Self::of(&key.chars().take(Self::MAXIMUM_LENGTH).collect::<String>())
        } else {
            key
        };

        (term.chars().count() >= Self::MINIMUM_LENGTH).then_some(term)
    }

    fn is_space(character: char) -> bool {
        matches!(
            character,
            '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | '\u{85}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
        )
    }
}
