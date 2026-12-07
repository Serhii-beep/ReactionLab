use reaction_lab_render::LayoutUnit;
use serde::Deserialize;

use crate::unchecked_unit_description::UncheckedUnitDescription;

#[derive(Deserialize)]
#[serde(try_from = "UncheckedUnitDescription")]
pub(crate) struct UnitDescription {
    unit: UncheckedUnitDescription,
}

impl TryFrom<UncheckedUnitDescription> for UnitDescription {
    type Error = String;

    fn try_from(unit: UncheckedUnitDescription) -> Result<Self, String> {
        if unit.bonds.iter().all(|bond| bond.joins_atoms_below(unit.atoms.len())) {
            Ok(Self { unit })
        } else {
            Err(format!("Unit {} has a bond to an atom it doesn't have.", unit.id))
        }
    }
}

impl From<UnitDescription> for LayoutUnit {
    fn from(description: UnitDescription) -> Self {
        let unit = description.unit;

        Self {
            id: unit.id,
            substance_id: unit.substance_id,
            atoms: unit.atoms.into_iter().map(Into::into).collect(),
            bonds: unit.bonds.into_iter().map(Into::into).collect(),
            crystallite: unit.crystallite,
        }
    }
}
