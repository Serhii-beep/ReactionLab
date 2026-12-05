use std::collections::HashMap;

use crate::catalog_match::CatalogMatch;
use crate::iso_timestamp::IsoTimestamp;
use crate::match_query::MatchQuery;
use crate::molecule_identity::MoleculeIdentity;
use crate::molecule_sketch::MoleculeSketch;
use crate::saved_molecule::SavedMolecule;
use crate::saved_outcome::SavedOutcome;
use crate::sketch_analysis::SketchAnalysis;
use crate::sketch_description::SketchDescription;
use crate::sketch_editor::SketchEditor;
use crate::substance_detail::SubstanceDetail;
use crate::substance_summary::SubstanceSummary;
use crate::user_molecules::UserMolecules;
use crate::valence_status::ValenceStatus;

pub(crate) struct MoleculeBuilder {
    pub(crate) open: bool,
    pub(crate) editor: SketchEditor,
    pub(crate) analysis: SketchAnalysis,
    pub(crate) catalog: CatalogMatch,
    pub(crate) element: String,
    pub(crate) show_symmetry: bool,
    identities: HashMap<u64, MoleculeIdentity>,
}

impl MoleculeBuilder {
    const STARTING_ELEMENT: &str = "C";

    pub(crate) fn new() -> Self {
        Self {
            open: false,
            editor: SketchEditor::new(),
            analysis: SketchAnalysis::new(),
            catalog: CatalogMatch::new(),
            element: Self::STARTING_ELEMENT.to_string(),
            show_symmetry: false,
            identities: HashMap::new(),
        }
    }

    pub(crate) fn identity(&self) -> MoleculeIdentity {
        self.identities.get(&self.editor.lineage()).cloned().unwrap_or_default()
    }

    pub(crate) fn name(&self) -> String {
        self.identity().name
    }

    pub(crate) fn editing_id(&self) -> Option<String> {
        self.identity().saved_id
    }

    pub(crate) fn description(&self) -> Option<&SketchDescription> {
        self.analysis.description(self.editor.sketch())
    }

    pub(crate) fn complete(&self) -> bool {
        self.analysis.complete(self.editor.sketch())
    }

    pub(crate) fn open_valences(&self) -> Vec<u32> {
        self.description()
            .map(|description| description.atoms.iter().map(|atom| atom.open_valence).collect())
            .unwrap_or_default()
    }

    pub(crate) fn incomplete_atoms(&self) -> usize {
        self.description().map_or(0, |description| {
            description.atoms.iter().filter(|atom| atom.status == ValenceStatus::NeedsBonds).count()
        })
    }

    pub(crate) fn can_save(&self) -> bool {
        self.description().is_some() && !self.editor.is_empty()
    }

    pub(crate) fn can_place(&self) -> bool {
        self.complete()
            && self.description().is_some_and(|description| description.charge == 0)
            && self.editor.connected()
            && !self.catalog.matching
    }

    pub(crate) fn match_query(&self) -> Option<MatchQuery> {
        let description = self.description()?;
        let hill = description.hill.clone().filter(|hill| !hill.is_empty())?;

        (self.complete() && self.editor.connected() && description.charge == 0)
            .then(|| MatchQuery { hill, sketch: self.editor.sketch().clone() })
    }

    pub(crate) fn rename(&mut self, name: String) {
        let identity = MoleculeIdentity { name, ..self.identity() };

        self.identify(identity);
    }

    pub(crate) fn start_new(&mut self) {
        self.editor.load(MoleculeSketch::default());
    }

    pub(crate) fn open_molecule(&mut self, molecule: &SavedMolecule) {
        self.editor.load(molecule.sketch.clone());
        self.identify(MoleculeIdentity { saved_id: Some(molecule.id.clone()), name: molecule.name.clone() });
        self.open = true;
    }

    pub(crate) fn save(&mut self, molecules: &mut UserMolecules) -> Option<SavedOutcome> {
        let placed = self.analysis.placed.clone().filter(|placed| placed.sketch == *self.editor.sketch())?;

        if !self.can_save() {
            return None;
        }

        let name = self.name_for(&placed.description);
        let previous = self.editing_id().and_then(|id| molecules.find(&id).cloned());

        if let Some(previous) = &previous
            && previous.name == name
            && previous.sketch == placed.sketch
        {
            return Some(SavedOutcome { molecule: previous.clone(), stored: true });
        }

        let molecule = SavedMolecule {
            id: previous.map_or_else(|| uuid::Uuid::new_v4().to_string(), |previous| previous.id),
            name,
            hill_formula: placed.description.hill.clone().unwrap_or_default(),
            grams_per_mole: placed.description.grams_per_mole,
            sketch: placed.sketch.clone(),
            positions_angstroms: placed
                .positions
                .iter()
                .flat_map(|position| [position.x, position.y, position.z])
                .collect(),
            saved_at: IsoTimestamp::now(),
        };
        let stored = molecules.save(molecule.clone());

        self.identify(MoleculeIdentity { saved_id: Some(molecule.id.clone()), name: molecule.name.clone() });

        Some(SavedOutcome { molecule, stored })
    }

    pub(crate) fn place(
        &mut self,
        molecules: &mut UserMolecules,
    ) -> Option<(SavedOutcome, SubstanceSummary, Option<SubstanceDetail>)> {
        let catalog_substance = self.catalog.found.clone();
        let outcome = if self.can_place() { self.save(molecules) } else { None }?;
        let placed = match catalog_substance {
            Some(detail) => (detail.summary(), None),
            None => (UserMolecules::summary_of(&outcome.molecule), Some(UserMolecules::detail_of(&outcome.molecule))),
        };

        self.open = false;

        Some((outcome, placed.0, placed.1))
    }

    pub(crate) fn forget(&mut self, molecules: &mut UserMolecules) -> Option<SavedMolecule> {
        let molecule = self.editing_id().and_then(|id| molecules.find(&id).cloned())?;

        molecules.remove(&molecule.id);

        let identity = MoleculeIdentity { saved_id: None, ..self.identity() };

        self.identify(identity);

        Some(molecule)
    }

    pub(crate) fn fill_hydrogens(&mut self) {
        let open_valences = self.open_valences();

        self.editor.fill_hydrogens(&open_valences);
    }

    fn name_for(&self, description: &SketchDescription) -> String {
        let typed = self.name().trim().to_string();

        if !typed.is_empty() {
            return typed;
        }

        self.catalog
            .found
            .as_ref()
            .map(|found| found.name.clone())
            .unwrap_or_else(|| description.hill.clone().unwrap_or_default())
    }

    fn identify(&mut self, identity: MoleculeIdentity) {
        self.identities.insert(self.editor.lineage(), identity);
    }
}
