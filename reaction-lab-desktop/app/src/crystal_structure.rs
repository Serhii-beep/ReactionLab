use crate::hole_set::HoleSet;
use crate::ion_count::IonCount;
use crate::ion_role::IonRole;
use crate::ionic_formula::IonicFormula;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum CrystalStructure {
    RockSalt,
    CesiumChloride,
    ZincBlende,
    Fluorite,
    Antifluorite,
    Layered,
    Corundum,
    AluminumChloride,
    AntiBixbyite,
    FilledFluorite,
}

impl CrystalStructure {
    const OCTAHEDRAL_RADIUS_RATIO: f64 = 0.414;
    const CUBIC_RADIUS_RATIO: f64 = 0.732;

    pub(crate) fn of(formula: &str, ions: &IonicFormula) -> Self {
        Self::named(formula).unwrap_or_else(|| Self::by_ratio(ions))
    }

    pub(crate) fn framework_role(self) -> IonRole {
        if self == Self::Fluorite { IonRole::Cation } else { IonRole::Anion }
    }

    pub(crate) fn hole_sets(self) -> &'static [HoleSet] {
        match self {
            Self::RockSalt | Self::Corundum | Self::AluminumChloride => &[HoleSet::Octahedral],
            Self::CesiumChloride => &[HoleSet::Cubic],
            Self::ZincBlende => &[HoleSet::TetrahedralAlternate],
            Self::Fluorite | Self::Antifluorite | Self::AntiBixbyite => &[HoleSet::Tetrahedral],
            Self::Layered => &[HoleSet::OctahedralLayers],
            Self::FilledFluorite => &[HoleSet::Tetrahedral, HoleSet::Octahedral],
        }
    }

    fn named(formula: &str) -> Option<Self> {
        match formula {
            "NaCl" | "KCl" | "LiCl" | "KI" | "AgCl" | "MgO" | "CaO" | "BaO" | "FeO" | "PbS" | "CaS" | "BaS" | "MgS"
            | "FeS" | "CaCO3" | "MgCO3" | "FeCO3" | "ZnCO3" | "NaNO3" | "LiNO3" => Some(Self::RockSalt),
            "NH4Cl" => Some(Self::CesiumChloride),
            "ZnS" | "AgI" | "ZnO" | "AlN" => Some(Self::ZincBlende),
            "Ba(NO3)2" | "Ca(NO3)2" | "Pb(NO3)2" => Some(Self::Fluorite),
            "PbI2" | "Mg(OH)2" | "Ca(OH)2" | "Fe(OH)2" | "MgCl2" | "FeCl2" => Some(Self::Layered),
            _ => None,
        }
    }

    fn by_ratio(ions: &IonicFormula) -> Self {
        let cation_count = IonCount::total_count(&ions.cations);
        let anion_count = IonCount::total_count(&ions.anions);
        let radius_ratio = IonCount::mean_radius(&ions.cations) / IonCount::mean_radius(&ions.anions);

        if cation_count == anion_count {
            return if radius_ratio >= Self::OCTAHEDRAL_RADIUS_RATIO { Self::RockSalt } else { Self::ZincBlende };
        }

        if anion_count == 2 * cation_count {
            return if radius_ratio >= Self::CUBIC_RADIUS_RATIO { Self::Fluorite } else { Self::Layered };
        }

        if cation_count == 2 * anion_count {
            Self::Antifluorite
        } else if 2 * anion_count == 3 * cation_count {
            Self::Corundum
        } else if anion_count == 3 * cation_count {
            Self::AluminumChloride
        } else if 2 * cation_count == 3 * anion_count {
            Self::AntiBixbyite
        } else {
            Self::FilledFluorite
        }
    }
}
