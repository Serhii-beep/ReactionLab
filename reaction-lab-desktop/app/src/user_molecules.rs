use std::fs;

use crate::app_directories::AppDirectories;
use crate::bond_type::BondType;
use crate::molecular_structure::MolecularStructure;
use crate::saved_molecule::SavedMolecule;
use crate::structure_atom::StructureAtom;
use crate::structure_bond::StructureBond;
use crate::substance_detail::SubstanceDetail;
use crate::substance_kind::SubstanceKind;
use crate::substance_summary::SubstanceSummary;

pub(crate) struct UserMolecules {
    pub(crate) molecules: Vec<SavedMolecule>,
    unreadable: Vec<serde_json::Value>,
}

impl UserMolecules {
    const FILE_NAME: &str = "molecules.json";
    const PREFIX: &str = "molecule:";
    const REVISION_SEPARATOR: char = '@';
    const CARBON: &str = "C";

    pub(crate) fn load() -> Self {
        let entries: Vec<serde_json::Value> = AppDirectories::settings()
            .and_then(|folder| fs::read_to_string(folder.join(Self::FILE_NAME)).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let mut molecules = Vec::new();
        let mut unreadable = Vec::new();

        for entry in entries {
            match serde_json::from_value::<SavedMolecule>(entry.clone()) {
                Ok(molecule) if molecule.is_valid() => molecules.push(molecule),
                _ => unreadable.push(entry),
            }
        }

        Self { molecules, unreadable }
    }

    pub(crate) fn find(&self, id: &str) -> Option<&SavedMolecule> {
        self.molecules.iter().find(|molecule| molecule.id == id)
    }

    pub(crate) fn save(&mut self, molecule: SavedMolecule) -> bool {
        self.molecules.retain(|existing| existing.id != molecule.id);
        self.molecules.insert(0, molecule);

        self.write()
    }

    pub(crate) fn remove(&mut self, id: &str) -> bool {
        self.molecules.retain(|molecule| molecule.id != id);

        self.write()
    }

    pub(crate) fn is_user_molecule_id(substance_id: &str) -> bool {
        substance_id.starts_with(Self::PREFIX)
    }

    pub(crate) fn substance_id_of(molecule: &SavedMolecule) -> String {
        format!("{}{}{}{}", Self::PREFIX, molecule.id, Self::REVISION_SEPARATOR, molecule.saved_at)
    }

    pub(crate) fn summary_of(molecule: &SavedMolecule) -> SubstanceSummary {
        SubstanceSummary {
            id: Self::substance_id_of(molecule),
            formula: molecule.hill_formula.clone(),
            name: molecule.name.clone(),
            kind: SubstanceKind::Molecular,
            is_organic: molecule.sketch.atoms.iter().any(|atom| atom.symbol == Self::CARBON),
            state_at_room_temperature: None,
            weight_grams_per_mole: molecule.grams_per_mole,
            category: None,
        }
    }

    pub(crate) fn detail_of(molecule: &SavedMolecule) -> SubstanceDetail {
        let summary = Self::summary_of(molecule);
        let positions = &molecule.positions_angstroms;

        SubstanceDetail {
            id: summary.id,
            formula: summary.formula,
            hill_formula: molecule.hill_formula.clone(),
            name: summary.name,
            iupac_name: None,
            description: None,
            safety_information: None,
            common_names: Vec::new(),
            uses: Vec::new(),
            interesting_facts: Vec::new(),
            kind: summary.kind,
            is_organic: summary.is_organic,
            state_at_room_temperature: None,
            weight_grams_per_mole: summary.weight_grams_per_mole,
            category: None,
            structure: Some(MolecularStructure {
                atoms: molecule
                    .sketch
                    .atoms
                    .iter()
                    .enumerate()
                    .map(|(index, atom)| StructureAtom {
                        symbol: atom.symbol.clone(),
                        x: positions.get(3 * index).copied().unwrap_or(0.0),
                        y: positions.get(3 * index + 1).copied().unwrap_or(0.0),
                        z: positions.get(3 * index + 2).copied().unwrap_or(0.0),
                    })
                    .collect(),
                bonds: molecule
                    .sketch
                    .bonds
                    .iter()
                    .map(|bond| StructureBond {
                        from_atom_index: bond.from,
                        to_atom_index: bond.to,
                        bond_type: match bond.order {
                            2 => BondType::Double,
                            3 => BondType::Triple,
                            _ => BondType::Single,
                        },
                    })
                    .collect(),
            }),
        }
    }

    fn write(&self) -> bool {
        let Some(folder) = AppDirectories::settings() else {
            return false;
        };
        let mut entries: Vec<serde_json::Value> =
            self.molecules.iter().filter_map(|molecule| serde_json::to_value(molecule).ok()).collect();

        entries.extend(self.unreadable.iter().cloned());

        let Ok(text) = serde_json::to_string_pretty(&entries) else {
            return false;
        };

        fs::create_dir_all(&folder).is_ok() && fs::write(folder.join(Self::FILE_NAME), text).is_ok()
    }
}
