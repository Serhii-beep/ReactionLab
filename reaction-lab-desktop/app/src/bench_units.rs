use std::collections::HashMap;

use reaction_lab_render::glam::DVec3;
use reaction_lab_render::{BondKind, IonMembership, LayoutUnit, Phase, UnitAtom, UnitBond};

use crate::atom_balls::AtomBalls;
use crate::crystal_lattice::CrystalLattice;
use crate::crystal_structure::CrystalStructure;
use crate::element_summary::ElementSummary;
use crate::hill_formula::HillFormula;
use crate::ion_role::IonRole;
use crate::ionic_formula::IonicFormula;
use crate::lattice_ion::LatticeIon;
use crate::matter_state::MatterState;
use crate::ring_layout::RingLayout;
use crate::substance_detail::SubstanceDetail;
use crate::substance_kind::SubstanceKind;
use crate::workspace_item::WorkspaceItem;

pub(crate) struct BenchUnits {
    lattices_by_formula_and_count: HashMap<String, Option<Vec<Vec<LatticeIon>>>>,
}

impl BenchUnits {
    pub(crate) const MAX_COPIES: u32 = 64;
    const UNKNOWN_STATE_PHASE: Phase = Phase::Gas;

    pub(crate) fn new() -> Self {
        Self { lattices_by_formula_and_count: HashMap::new() }
    }

    pub(crate) fn build(
        &mut self,
        entries: &[WorkspaceItem],
        details: &HashMap<String, SubstanceDetail>,
        elements: &[ElementSummary],
        states_by_substance_id: &HashMap<String, MatterState>,
    ) -> Vec<LayoutUnit> {
        if elements.is_empty() {
            return Vec::new();
        }

        let elements_by_symbol: HashMap<&str, &ElementSummary> =
            elements.iter().map(|element| (element.symbol.as_str(), element)).collect();
        let mut units = Vec::new();

        for entry in entries {
            let Some(detail) = details.get(&entry.substance.id) else {
                continue;
            };
            let copies = entry.count.min(Self::MAX_COPIES) as usize;
            let phase =
                Self::phase_of(states_by_substance_id.get(&detail.id).copied().or(detail.state_at_room_temperature));

            match self.ionic_units(detail, copies, phase, &elements_by_symbol) {
                Some(ionic) => units.extend(ionic),
                None => {
                    let (atoms, bonds) = Self::unit_of(detail, phase, &elements_by_symbol);

                    units.extend((0..copies).map(|copy| LayoutUnit {
                        id: format!("{}#{copy}", detail.id),
                        substance_id: detail.id.clone(),
                        atoms: atoms.clone(),
                        bonds: bonds.clone(),
                        crystallite: false,
                    }));
                }
            }
        }

        units
    }

    pub(crate) fn phase_of(state: Option<MatterState>) -> Phase {
        state.map_or(Self::UNKNOWN_STATE_PHASE, MatterState::phase)
    }

    fn ionic_units(
        &mut self,
        detail: &SubstanceDetail,
        copies: usize,
        phase: Phase,
        elements: &HashMap<&str, &ElementSummary>,
    ) -> Option<Vec<LayoutUnit>> {
        if detail.kind != SubstanceKind::Ionic {
            return None;
        }

        let formula = IonicFormula::parse(&detail.formula)?;
        let key = format!("{}|{copies}", detail.formula);
        let lattice = self
            .lattices_by_formula_and_count
            .entry(key)
            .or_insert_with(|| {
                CrystalLattice::crystallite_of(&formula, CrystalStructure::of(&detail.formula, &formula), copies)
            })
            .as_ref()?;

        Some(
            lattice
                .iter()
                .enumerate()
                .map(|(copy, ions)| {
                    let (atoms, bonds) = Self::unit_of_ions(ions, phase, elements);

                    LayoutUnit {
                        id: format!("{}#{copy}", detail.id),
                        substance_id: detail.id.clone(),
                        atoms,
                        bonds,
                        crystallite: true,
                    }
                })
                .collect(),
        )
    }

    pub(crate) fn unit_of_ions(
        ions: &[LatticeIon],
        phase: Phase,
        elements: &HashMap<&str, &ElementSummary>,
    ) -> (Vec<UnitAtom>, Vec<UnitBond>) {
        let mut atoms: Vec<UnitAtom> = Vec::new();
        let mut bonds: Vec<UnitBond> = Vec::new();
        let mut ion_atoms: Vec<(IonRole, Vec<usize>)> = Vec::new();

        for (index, lattice_ion) in ions.iter().enumerate() {
            let first = atoms.len();
            let geometry = &lattice_ion.ion.species.geometry;
            let monatomic = geometry.atoms.len() == 1;
            let charge =
                if lattice_ion.role == IonRole::Cation { lattice_ion.ion.charge } else { -lattice_ion.ion.charge };

            for member in &geometry.atoms {
                let element = elements.get(member.symbol).copied();

                atoms.push(UnitAtom {
                    symbol: member.symbol.to_string(),
                    phase,
                    color: AtomBalls::color_of(element),
                    radius: if monatomic {
                        AtomBalls::radius_of(lattice_ion.ion.radius_angstrom())
                    } else {
                        AtomBalls::covalent_radius_of(element)
                    },
                    position: member.position + lattice_ion.position,
                    ion: Some(IonMembership { index, charge }),
                });
            }

            bonds.extend(geometry.bonds.iter().map(|bond| UnitBond {
                from: bond.from + first,
                to: bond.to + first,
                kind: bond.kind,
            }));
            ion_atoms.push((lattice_ion.role, (first..first + geometry.atoms.len()).collect()));
        }

        bonds.extend(Self::contact_bonds(&ion_atoms, &atoms));

        (atoms, bonds)
    }

    fn contact_bonds(ions: &[(IonRole, Vec<usize>)], atoms: &[UnitAtom]) -> Vec<UnitBond> {
        let mut joined: Vec<usize> = vec![0];
        let mut bonds = Vec::new();

        while joined.len() < ions.len() {
            let mut shortest: Option<(usize, usize, usize, f64)> = None;

            for ion_index in 0..ions.len() {
                for joined_index in &joined {
                    if joined.contains(&ion_index) || ions[*joined_index].0 == ions[ion_index].0 {
                        continue;
                    }

                    let link = Self::closest_pair(&ions[*joined_index], &ions[ion_index], atoms, ion_index);

                    if shortest.is_none_or(|(_, _, _, distance)| link.3 < distance) {
                        shortest = Some(link);
                    }
                }
            }

            let Some((ion_index, from, to, _)) = shortest else {
                break;
            };

            joined.push(ion_index);
            bonds.push(UnitBond { from, to, kind: BondKind::Ionic });
        }

        bonds
    }

    fn closest_pair(
        joined_ion: &(IonRole, Vec<usize>),
        new_ion: &(IonRole, Vec<usize>),
        atoms: &[UnitAtom],
        ion_index: usize,
    ) -> (usize, usize, usize, f64) {
        let (cation, anion) =
            if joined_ion.0 == IonRole::Cation { (joined_ion, new_ion) } else { (new_ion, joined_ion) };
        let mut closest = (ion_index, cation.1[0], anion.1[0], f64::INFINITY);

        for from in &cation.1 {
            for to in &anion.1 {
                let distance = atoms[*from].position.distance(atoms[*to].position);

                if distance < closest.3 {
                    closest = (ion_index, *from, *to, distance);
                }
            }
        }

        closest
    }

    fn unit_of(
        detail: &SubstanceDetail,
        phase: Phase,
        elements: &HashMap<&str, &ElementSummary>,
    ) -> (Vec<UnitAtom>, Vec<UnitBond>) {
        let describe = |symbol: &str, position: DVec3| {
            let element = elements.get(symbol).copied();

            UnitAtom {
                symbol: symbol.to_string(),
                phase,
                color: AtomBalls::color_of(element),
                radius: AtomBalls::covalent_radius_of(element),
                position,
                ion: None,
            }
        };

        if let Some(structure) = &detail.structure {
            return (
                structure.atoms.iter().map(|atom| describe(&atom.symbol, DVec3::new(atom.x, atom.y, atom.z))).collect(),
                structure
                    .bonds
                    .iter()
                    .map(|bond| UnitBond {
                        from: bond.from_atom_index,
                        to: bond.to_atom_index,
                        kind: bond.bond_type.kind(),
                    })
                    .collect(),
            );
        }

        let symbols: Vec<String> = HillFormula::terms(&detail.hill_formula)
            .into_iter()
            .flat_map(|term| std::iter::repeat_n(term.symbol, term.count as usize))
            .collect();
        let radii: Vec<f64> = symbols
            .iter()
            .map(|symbol| AtomBalls::covalent_radius_of(elements.get(symbol.as_str()).copied()))
            .collect();
        let positions = RingLayout::positions(&radii);
        let kind = match detail.kind {
            SubstanceKind::Ionic => BondKind::Ionic,
            SubstanceKind::Metallic => BondKind::Metallic,
            SubstanceKind::Molecular | SubstanceKind::Monatomic | SubstanceKind::NetworkCovalent => BondKind::Single,
        };

        (
            symbols.iter().zip(positions).map(|(symbol, position)| describe(symbol, position)).collect(),
            Self::ring_bonds(symbols.len(), kind),
        )
    }

    fn ring_bonds(count: usize, kind: BondKind) -> Vec<UnitBond> {
        match count {
            0 | 1 => Vec::new(),
            2 => vec![UnitBond { from: 0, to: 1, kind }],
            _ => (0..count).map(|index| UnitBond { from: index, to: (index + 1) % count, kind }).collect(),
        }
    }
}
