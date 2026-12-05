use std::f64::consts::PI;

use reaction_lab_render::glam::DVec3;
use reaction_lab_render::{BondKind, UnitBond};

use crate::geometry_atom::GeometryAtom;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IonGeometry {
    pub(crate) atoms: Vec<GeometryAtom>,
    pub(crate) bonds: Vec<UnitBond>,
}

impl IonGeometry {
    const TRIGONAL_DEGREES: [f64; 3] = [90.0, 210.0, 330.0];
    const CARBOXYLATE_HALF_ANGLE_DEGREES: f64 = 62.5;
    const HYDROXYL_TURN_DEGREES: f64 = 70.0;
    const METHYL_POLAR_COSINE: f64 = -1.0 / 3.0;
    const METHYL_AZIMUTH_DEGREES: [f64; 3] = [0.0, 120.0, 240.0];

    pub(crate) fn monatomic(symbol: &'static str) -> Self {
        Self { atoms: vec![GeometryAtom { symbol, position: DVec3::ZERO }], bonds: Vec::new() }
    }

    pub(crate) fn tetrahedral(
        center: &'static str,
        ligand: &'static str,
        length_angstrom: f64,
        kind: BondKind,
    ) -> Self {
        let directions = [
            DVec3::new(1.0, 1.0, 1.0),
            DVec3::new(-1.0, -1.0, 1.0),
            DVec3::new(-1.0, 1.0, -1.0),
            DVec3::new(1.0, -1.0, -1.0),
        ]
        .map(|direction| direction * (1.0 / direction.length()));
        let mut atoms = vec![GeometryAtom { symbol: center, position: DVec3::ZERO }];

        atoms.extend(
            directions.iter().map(|direction| GeometryAtom { symbol: ligand, position: *direction * length_angstrom }),
        );

        Self { atoms, bonds: (1..=4).map(|to| UnitBond { from: 0, to, kind }).collect() }
    }

    pub(crate) fn trigonal(center: &'static str, ligand: &'static str, length_angstrom: f64) -> Self {
        let mut atoms = vec![GeometryAtom { symbol: center, position: DVec3::ZERO }];

        atoms.extend(
            Self::TRIGONAL_DEGREES
                .iter()
                .map(|degrees| GeometryAtom { symbol: ligand, position: Self::in_plane(*degrees, length_angstrom) }),
        );

        Self { atoms, bonds: (1..=3).map(|to| UnitBond { from: 0, to, kind: BondKind::Aromatic }).collect() }
    }

    pub(crate) fn diatomic(first: &'static str, second: &'static str, length_angstrom: f64) -> Self {
        Self {
            atoms: vec![
                GeometryAtom { symbol: first, position: DVec3::ZERO },
                GeometryAtom { symbol: second, position: DVec3::new(length_angstrom, 0.0, 0.0) },
            ],
            bonds: vec![UnitBond { from: 0, to: 1, kind: BondKind::Single }],
        }
    }

    pub(crate) fn hydroxide() -> Self {
        Self {
            atoms: vec![
                GeometryAtom { symbol: "O", position: DVec3::ZERO },
                GeometryAtom { symbol: "H", position: DVec3::new(0.0, 0.97, 0.0) },
            ],
            bonds: vec![UnitBond { from: 0, to: 1, kind: BondKind::Single }],
        }
    }

    pub(crate) fn bicarbonate() -> Self {
        let hydroxyl_oxygen = Self::in_plane(Self::TRIGONAL_DEGREES[2], 1.34);

        Self {
            atoms: vec![
                GeometryAtom { symbol: "C", position: DVec3::ZERO },
                GeometryAtom { symbol: "O", position: Self::in_plane(Self::TRIGONAL_DEGREES[0], 1.26) },
                GeometryAtom { symbol: "O", position: Self::in_plane(Self::TRIGONAL_DEGREES[1], 1.26) },
                GeometryAtom { symbol: "O", position: hydroxyl_oxygen },
                GeometryAtom {
                    symbol: "H",
                    position: Self::in_plane(Self::TRIGONAL_DEGREES[2] + Self::HYDROXYL_TURN_DEGREES, 0.97)
                        + hydroxyl_oxygen,
                },
            ],
            bonds: vec![
                UnitBond { from: 0, to: 1, kind: BondKind::Aromatic },
                UnitBond { from: 0, to: 2, kind: BondKind::Aromatic },
                UnitBond { from: 0, to: 3, kind: BondKind::Single },
                UnitBond { from: 3, to: 4, kind: BondKind::Single },
            ],
        }
    }

    pub(crate) fn acetate() -> Self {
        let methyl = DVec3::new(0.0, -1.52, 0.0);
        let horizontal = (1.0 - Self::METHYL_POLAR_COSINE * Self::METHYL_POLAR_COSINE).sqrt();
        let hydrogens = Self::METHYL_AZIMUTH_DEGREES.map(|degrees| {
            let radians = (degrees * PI) / 180.0;

            DVec3::new(horizontal * radians.cos(), Self::METHYL_POLAR_COSINE, horizontal * radians.sin()) * 1.09
                + methyl
        });
        let mut atoms = vec![
            GeometryAtom { symbol: "C", position: DVec3::ZERO },
            GeometryAtom { symbol: "O", position: Self::in_plane(90.0 - Self::CARBOXYLATE_HALF_ANGLE_DEGREES, 1.26) },
            GeometryAtom { symbol: "O", position: Self::in_plane(90.0 + Self::CARBOXYLATE_HALF_ANGLE_DEGREES, 1.26) },
            GeometryAtom { symbol: "C", position: methyl },
        ];
        let mut bonds = vec![
            UnitBond { from: 0, to: 1, kind: BondKind::Aromatic },
            UnitBond { from: 0, to: 2, kind: BondKind::Aromatic },
            UnitBond { from: 0, to: 3, kind: BondKind::Single },
        ];

        for (index, position) in hydrogens.into_iter().enumerate() {
            atoms.push(GeometryAtom { symbol: "H", position });
            bonds.push(UnitBond { from: 3, to: index + 4, kind: BondKind::Single });
        }

        Self { atoms, bonds }
    }

    fn in_plane(degrees: f64, length_angstrom: f64) -> DVec3 {
        let radians = (degrees * PI) / 180.0;

        DVec3::new(radians.cos() * length_angstrom, radians.sin() * length_angstrom, 0.0)
    }
}
