use crate::engine::Engine;
use crate::engine_operation::EngineOperation;
use crate::engine_topic::EngineTopic;
use crate::molecule_sketch::MoleculeSketch;
use crate::placed_sketch::PlacedSketch;
use crate::sketch_description::SketchDescription;
use crate::sketch_geometry::SketchGeometry;
use crate::sketch_request::SketchRequest;
use crate::valence_status::ValenceStatus;

pub(crate) struct SketchAnalysis {
    pub(crate) placed: Option<PlacedSketch>,
    pub(crate) failure: Option<String>,
    placed_lineage: Option<u64>,
    in_flight: Option<(u64, MoleculeSketch, u64)>,
    waiting: Option<(MoleculeSketch, u64)>,
    last_generation: u64,
}

impl SketchAnalysis {
    pub(crate) fn new() -> Self {
        Self { placed: None, failure: None, placed_lineage: None, in_flight: None, waiting: None, last_generation: 0 }
    }

    pub(crate) fn up_to_date(&self, sketch: &MoleculeSketch) -> bool {
        self.placed.as_ref().is_some_and(|placed| placed.sketch == *sketch)
    }

    pub(crate) fn description(&self, sketch: &MoleculeSketch) -> Option<&SketchDescription> {
        self.placed.as_ref().filter(|placed| placed.sketch == *sketch).map(|placed| &placed.description)
    }

    pub(crate) fn complete(&self, sketch: &MoleculeSketch) -> bool {
        self.description(sketch).is_some_and(|description| {
            !description.atoms.is_empty()
                && description.geometry_error.is_none()
                && description.atoms.iter().all(|atom| atom.status == ValenceStatus::Complete)
        })
    }

    pub(crate) fn follow(&mut self, sketch: &MoleculeSketch, lineage: u64, engine: &mut Engine) {
        let current = (sketch.clone(), lineage);
        let known = match (&self.waiting, &self.in_flight) {
            (Some(waiting), _) => *waiting == current,
            (None, Some((_, sketch, lineage))) => *sketch == current.0 && *lineage == current.1,
            (None, None) => {
                self.placed.as_ref().is_some_and(|placed| placed.sketch == current.0)
                    && self.placed_lineage == Some(lineage)
            }
        };

        if known {
            return;
        }

        if self.in_flight.is_some() {
            self.waiting = Some(current);
        } else {
            self.describe(current.0, current.1, engine);
        }
    }

    pub(crate) fn receive(&mut self, generation: u64, answer: Result<String, String>, engine: &mut Engine) {
        let Some((sent, sketch, lineage)) = self.in_flight.take() else {
            return;
        };

        if sent != generation {
            self.in_flight = Some((sent, sketch, lineage));

            return;
        }

        match answer
            .and_then(|body| serde_json::from_str::<SketchDescription>(&body).map_err(|error| error.to_string()))
        {
            Ok(description) => self.accept(&sketch, lineage, description),
            Err(reason) => self.failure = Some(reason),
        }

        if let Some((next, next_lineage)) = self.waiting.take() {
            self.describe(next, next_lineage, engine);
        }
    }

    fn describe(&mut self, sketch: MoleculeSketch, lineage: u64, engine: &mut Engine) {
        if sketch.atoms.is_empty() {
            self.accept(&sketch, lineage, SketchDescription::default());

            return;
        }

        let Ok(json) = serde_json::to_string(&SketchRequest::of(&sketch)) else {
            return;
        };

        self.last_generation += 1;

        if engine.ask(
            EngineTopic::SketchDescription { generation: self.last_generation },
            EngineOperation::DescribeSketch,
            json,
        ) {
            self.in_flight = Some((self.last_generation, sketch, lineage));
        } else {
            self.failure = Some("The chemistry engine is unavailable.".to_string());
        }
    }

    fn accept(&mut self, sketch: &MoleculeSketch, lineage: u64, description: SketchDescription) {
        let previous = self.placed.as_ref().filter(|_| self.placed_lineage == Some(lineage));

        self.placed = Some(SketchGeometry::place(sketch, description, previous));
        self.placed_lineage = Some(lineage);
        self.failure = None;
    }
}
