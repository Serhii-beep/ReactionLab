use crate::BondKind;
use crate::bond_stroke::BondStroke;

pub(crate) struct BondLine {
    pub(crate) offset: f64,
    pub(crate) radius: f64,
    pub(crate) stroke: BondStroke,
}

impl BondLine {
    pub(crate) const PARTIAL: [Self; 1] = [Self { offset: 0.0, radius: 0.06, stroke: BondStroke::Dashed }];
    const SINGLE: [Self; 1] = [Self::solid(0.0, 0.08)];
    const DOUBLE: [Self; 2] = [Self::solid(-0.11, 0.055), Self::solid(0.11, 0.055)];
    const TRIPLE: [Self; 3] = [Self::solid(-0.15, 0.048), Self::solid(0.0, 0.048), Self::solid(0.15, 0.048)];
    const AROMATIC: [Self; 2] =
        [Self::solid(0.0, 0.065), Self { offset: 0.15, radius: 0.04, stroke: BondStroke::Dashed }];
    const IONIC: [Self; 1] = [Self { offset: 0.0, radius: 0.06, stroke: BondStroke::Dashed }];
    const HYDROGEN: [Self; 1] = [Self { offset: 0.0, radius: 0.045, stroke: BondStroke::Dotted }];

    pub(crate) fn all_of(kind: BondKind) -> &'static [Self] {
        match kind {
            BondKind::Single | BondKind::Metallic => &Self::SINGLE,
            BondKind::Double => &Self::DOUBLE,
            BondKind::Triple => &Self::TRIPLE,
            BondKind::Aromatic => &Self::AROMATIC,
            BondKind::Ionic => &Self::IONIC,
            BondKind::Hydrogen => &Self::HYDROGEN,
        }
    }

    pub(crate) fn lines_of(kind: BondKind, partial: bool) -> &'static [Self] {
        if partial { &Self::PARTIAL } else { Self::all_of(kind) }
    }

    pub(crate) fn draws_side_lines(kind: BondKind) -> bool {
        Self::all_of(kind).iter().any(|line| line.offset != 0.0)
    }

    const fn solid(offset: f64, radius: f64) -> Self {
        Self { offset, radius, stroke: BondStroke::Solid }
    }
}
