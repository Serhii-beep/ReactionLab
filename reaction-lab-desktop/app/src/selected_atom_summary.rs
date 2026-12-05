use crate::chem_formula_view::ChemFormulaView;
use crate::molecule_sketch::MoleculeSketch;
use crate::placed_sketch::PlacedSketch;
use crate::sketch_atom_description::SketchAtomDescription;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SelectedAtomSummary {
    pub(crate) number: usize,
    pub(crate) symbol: String,
    pub(crate) neighbors: Vec<String>,
    pub(crate) formal_charge: i32,
    pub(crate) charge_text: String,
    pub(crate) inferred: bool,
    pub(crate) explicit: bool,
    pub(crate) lone_pairs: u32,
    pub(crate) open_valence: u32,
}

impl SelectedAtomSummary {
    pub(crate) fn of(index: Option<usize>, sketch: &MoleculeSketch, placed: Option<&PlacedSketch>) -> Option<Self> {
        let index = index?;
        let atom = sketch.atoms.get(index)?;
        let described = placed
            .and_then(|placed| {
                let placed_index = placed.sketch.index_of_key(atom.key)?;

                placed.description.atoms.get(placed_index).cloned()
            })
            .unwrap_or_else(SketchAtomDescription::unchecked);
        let formal_charge = atom.formal_charge.unwrap_or(described.formal_charge);

        Some(Self {
            number: index + 1,
            symbol: atom.symbol.clone(),
            neighbors: sketch.neighbor_symbols_of(index),
            formal_charge,
            charge_text: ChemFormulaView::charge_text(formal_charge).unwrap_or_default(),
            inferred: atom.formal_charge.is_none() && described.formal_charge_inferred,
            explicit: atom.formal_charge.is_some(),
            lone_pairs: described.lone_pairs,
            open_valence: described.open_valence,
        })
    }
}
