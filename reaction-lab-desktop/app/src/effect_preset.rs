use reaction_lab_render::ActivationSource;

use crate::reaction_summary::ReactionSummary;

pub(crate) struct EffectPreset;

impl EffectPreset {
    const KEYS: [&str; 22] = [
        "white-precipitate",
        "blue-flame",
        "warm-glow",
        "color-change",
        "ionic-crystallization",
        "vigorous-bubbling",
        "furnace-heat",
        "steam-burst",
        "skittering-flame",
        "white-smoke",
        "foaming-eruption",
        "brilliant-white-flare",
        "gentle-glow",
        "white-hot-flame",
        "ember-glow",
        "foaming-gas",
        "electric-arc",
        "catalytic-glow",
        "golden-precipitate",
        "sunlight-absorption",
        "explosive-flash",
        "gentle-gas",
    ];

    pub(crate) fn key_of(reaction: &ReactionSummary) -> Option<&str> {
        reaction.effect_preset_key.as_deref().filter(|key| Self::KEYS.contains(key))
    }

    pub(crate) fn flight_share_of(reaction: &ReactionSummary) -> f64 {
        match Self::key_of(reaction) {
            Some("explosive-flash") => 0.6,
            Some("blue-flame") => 0.45,
            _ => 0.35,
        }
    }

    pub(crate) fn activation_source_of(reaction: &ReactionSummary) -> ActivationSource {
        match Self::key_of(reaction) {
            Some("electric-arc") => ActivationSource::Current,
            Some("sunlight-absorption") => ActivationSource::Light,
            _ => ActivationSource::Heat,
        }
    }
}
