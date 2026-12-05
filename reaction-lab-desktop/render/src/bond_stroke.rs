use crate::stroke_pattern::StrokePattern;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BondStroke {
    Solid,
    Dashed,
    Dotted,
}

impl BondStroke {
    pub(crate) fn pattern(self) -> Option<StrokePattern> {
        match self {
            Self::Solid => None,
            Self::Dashed => Some(StrokePattern { period: 0.3, duty: 0.6 }),
            Self::Dotted => Some(StrokePattern { period: 0.16, duty: 0.0 }),
        }
    }
}
