use std::sync::LazyLock;

use reaction_lab_render::BondKind;

use crate::ion_geometry::IonGeometry;
use crate::ion_role::IonRole;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IonSpecies {
    pub(crate) token: &'static str,
    pub(crate) role: IonRole,
    pub(crate) radius_angstrom_by_charge: Vec<(i32, f64)>,
    pub(crate) geometry: IonGeometry,
}

impl IonSpecies {
    pub(crate) fn table() -> &'static [Self] {
        static TABLE: LazyLock<Vec<IonSpecies>> = LazyLock::new(IonSpecies::build_table);

        &TABLE
    }

    pub(crate) fn first_charge(&self) -> i32 {
        self.radius_angstrom_by_charge.first().map_or(0, |(charge, _)| *charge)
    }

    pub(crate) fn radius_for(&self, charge: i32) -> Option<f64> {
        self.radius_angstrom_by_charge.iter().find(|(known, _)| *known == charge).map(|(_, radius)| *radius)
    }

    fn build_table() -> Vec<Self> {
        let cation = IonRole::Cation;
        let anion = IonRole::Anion;

        vec![
            Self::monatomic("Li", cation, &[(1, 0.76)]),
            Self::monatomic("Na", cation, &[(1, 1.02)]),
            Self::monatomic("K", cation, &[(1, 1.38)]),
            Self::monatomic("Ag", cation, &[(1, 1.15)]),
            Self::monatomic("Mg", cation, &[(2, 0.72)]),
            Self::monatomic("Ca", cation, &[(2, 1.0)]),
            Self::monatomic("Ba", cation, &[(2, 1.35)]),
            Self::monatomic("Zn", cation, &[(2, 0.74)]),
            Self::monatomic("Cu", cation, &[(2, 0.73), (1, 0.77)]),
            Self::monatomic("Fe", cation, &[(2, 0.78), (3, 0.645)]),
            Self::monatomic("Pb", cation, &[(2, 1.19)]),
            Self::monatomic("Al", cation, &[(3, 0.535)]),
            Self::polyatomic("NH4", cation, (1, 1.48), IonGeometry::tetrahedral("N", "H", 1.03, BondKind::Single)),
            Self::monatomic("F", anion, &[(1, 1.33)]),
            Self::monatomic("Cl", anion, &[(1, 1.81)]),
            Self::monatomic("Br", anion, &[(1, 1.96)]),
            Self::monatomic("I", anion, &[(1, 2.2)]),
            Self::monatomic("O", anion, &[(2, 1.4)]),
            Self::monatomic("S", anion, &[(2, 1.84)]),
            Self::monatomic("N", anion, &[(3, 1.46)]),
            Self::polyatomic("OH", anion, (1, 1.37), IonGeometry::hydroxide()),
            Self::polyatomic("NO3", anion, (1, 1.79), IonGeometry::trigonal("N", "O", 1.25)),
            Self::polyatomic("CO3", anion, (2, 1.78), IonGeometry::trigonal("C", "O", 1.29)),
            Self::polyatomic("HCO3", anion, (1, 1.56), IonGeometry::bicarbonate()),
            Self::polyatomic("SO4", anion, (2, 2.3), IonGeometry::tetrahedral("S", "O", 1.49, BondKind::Aromatic)),
            Self::polyatomic("PO4", anion, (3, 2.38), IonGeometry::tetrahedral("P", "O", 1.54, BondKind::Aromatic)),
            Self::polyatomic("MnO4", anion, (1, 2.4), IonGeometry::tetrahedral("Mn", "O", 1.63, BondKind::Aromatic)),
            Self::polyatomic("ClO", anion, (1, 1.72), IonGeometry::diatomic("Cl", "O", 1.69)),
            Self::polyatomic("CH3COO", anion, (1, 1.62), IonGeometry::acetate()),
        ]
    }

    fn monatomic(symbol: &'static str, role: IonRole, radius_angstrom_by_charge: &[(i32, f64)]) -> Self {
        Self {
            token: symbol,
            role,
            radius_angstrom_by_charge: radius_angstrom_by_charge.to_vec(),
            geometry: IonGeometry::monatomic(symbol),
        }
    }

    fn polyatomic(
        token: &'static str,
        role: IonRole,
        radius_angstrom_by_charge: (i32, f64),
        geometry: IonGeometry,
    ) -> Self {
        Self { token, role, radius_angstrom_by_charge: vec![radius_angstrom_by_charge], geometry }
    }
}
