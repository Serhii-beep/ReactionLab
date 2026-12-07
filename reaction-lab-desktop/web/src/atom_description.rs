use reaction_lab_render::UnitAtom;
use serde::Deserialize;

use crate::ion_description::IonDescription;
use crate::phase_name::PhaseName;
use crate::point_description::PointDescription;
use crate::rgb_description::RgbDescription;

#[derive(Deserialize)]
pub(crate) struct AtomDescription {
    symbol: String,
    phase: PhaseName,
    color: RgbDescription,
    radius: f64,
    position: PointDescription,
    ion: Option<IonDescription>,
}

impl From<AtomDescription> for UnitAtom {
    fn from(atom: AtomDescription) -> Self {
        Self {
            symbol: atom.symbol,
            phase: atom.phase.into(),
            color: atom.color.into(),
            radius: atom.radius,
            position: atom.position.into(),
            ion: atom.ion.map(Into::into),
        }
    }
}
