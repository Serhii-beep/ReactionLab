#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReactionPhaseName {
    Approach,
    Collision,
    BondsBreak,
    TransitionState,
    BondsForm,
    Separation,
}

impl ReactionPhaseName {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Approach => "approach",
            Self::Collision => "collision",
            Self::BondsBreak => "bondsBreak",
            Self::TransitionState => "transitionState",
            Self::BondsForm => "bondsForm",
            Self::Separation => "separation",
        }
    }
}
