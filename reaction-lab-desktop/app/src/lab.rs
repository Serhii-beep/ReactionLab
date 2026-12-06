use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use reaction_lab_render::BenchAmbient;
use reaction_lab_ui::SlidePhase;

use winit::event_loop::EventLoopProxy;

use crate::answer_failure::AnswerFailure;
use crate::answer_topic::AnswerTopic;
use crate::app_event::AppEvent;
use crate::bench_change::BenchChange;
use crate::bench_prediction::BenchPrediction;
use crate::bench_units::BenchUnits;
use crate::builder_status::BuilderStatus;
use crate::builder_target::BuilderTarget;
use crate::button_variant::ButtonVariant;
use crate::catalog::Catalog;
use crate::catalog_event::CatalogEvent;
use crate::catalog_reply::CatalogReply;
use crate::conditions_analysis::ConditionsAnalysis;
use crate::conditions_fix_kind::ConditionsFixKind;
use crate::conditions_format::ConditionsFormat;
use crate::cursor_page::CursorPage;
use crate::decimal_format::DecimalFormat;
use crate::element_summary::ElementSummary;
use crate::engine::Engine;
use crate::engine_reply::EngineReply;
use crate::engine_topic::EngineTopic;
use crate::focused_conditions::FocusedConditions;
use crate::grid_step::GridStep;
use crate::hovered_unit::HoveredUnit;
use crate::lab_conditions::LabConditions;
use crate::lab_message::LabMessage;
use crate::lab_settings::LabSettings;
use crate::lab_states::LabStates;
use crate::language::Language;
use crate::listing_kind::ListingKind;
use crate::matter_state::MatterState;
use crate::message_argument::MessageArgument;
use crate::messages::Messages;
use crate::missing_reactant::MissingReactant;
use crate::molecule_builder::MoleculeBuilder;
use crate::palette_choice::PaletteChoice;
use crate::palette_option::PaletteOption;
use crate::periodic_cell::PeriodicCell;
use crate::reaction_matches::ReactionMatches;
use crate::reaction_outcome::ReactionOutcome;
use crate::reaction_run::ReactionRun;
use crate::reaction_script_builder::ReactionScriptBuilder;
use crate::reaction_summary::ReactionSummary;
use crate::readiness::Readiness;
use crate::run_event::RunEvent;
use crate::run_status::RunStatus;
use crate::scene_request::SceneRequest;
use crate::scored_reaction::ScoredReaction;
use crate::search_key::SearchKey;
use crate::select_menu::SelectMenu;
use crate::substance_listing::SubstanceListing;
use crate::substance_summary::SubstanceSummary;
use crate::theme_choice::ThemeChoice;
use crate::third_party_notices::ThirdPartyNotices;
use crate::toast::Toast;
use crate::toast_action::ToastAction;
use crate::toast_tone::ToastTone;
use crate::toasts::Toasts;
use crate::update_check_kind::UpdateCheckKind;
use crate::update_offer::UpdateOffer;
use crate::update_reply::UpdateReply;
use crate::update_state::UpdateState;
use crate::update_support::UpdateSupport;
use crate::updates::Updates;
use crate::user_molecules::UserMolecules;
use crate::workspace::Workspace;
use crate::workspace_item::WorkspaceItem;

pub(crate) struct Lab {
    pub(crate) messages: Messages,
    pub(crate) catalog: Catalog,
    pub(crate) workspace: Workspace,
    pub(crate) palette_listing: SubstanceListing,
    pub(crate) element_listing: SubstanceListing,
    pub(crate) reactions: ReactionMatches,
    pub(crate) conditions: LabConditions,
    pub(crate) analysis: ConditionsAnalysis,
    pub(crate) engine: Engine,
    pub(crate) run: ReactionRun,
    pub(crate) prediction: BenchPrediction,
    pub(crate) builder: MoleculeBuilder,
    pub(crate) molecules: UserMolecules,
    pub(crate) builder_hovered: Option<BuilderTarget>,
    pub(crate) toasts: Toasts,
    pub(crate) updates: Updates,
    pub(crate) app_about_open: bool,
    pub(crate) palette_open: bool,
    pub(crate) palette_query: String,
    pub(crate) palette_active: Option<usize>,
    pub(crate) reactions_open: bool,
    pub(crate) table_open: bool,
    pub(crate) table_element: Option<String>,
    pub(crate) about_open: bool,
    pub(crate) about_substance_id: Option<String>,
    pub(crate) conditions_open: bool,
    pub(crate) reaction_menu: SelectMenu,
    pub(crate) language_menu_open: bool,
    pub(crate) theme_menu_open: bool,
    pub(crate) theme_choice: ThemeChoice,
    pub(crate) hovered: Option<HoveredUnit>,
    pub(crate) clicked_unit_id: Option<String>,
    pub(crate) stocking_reaction_id: Option<String>,
    pub(crate) announcement: String,
    pub(crate) scrub_hover: Option<f32>,
    requested_selection: Option<String>,
    palette_search_due: Option<Instant>,
    palette_identities: Vec<String>,
    stock_pending: Vec<MissingReactant>,
    adding_pending: Vec<(String, String)>,
    reduced_motion: bool,
    buildable: Option<Vec<String>>,
    announced_builder: String,
    previous_bench: Vec<WorkspaceItem>,
    announced_reactions: String,
    catalog_notice: Option<u64>,
    offline_notice: Option<u64>,
    update_notice: Option<u64>,
    update_notice_hidden: bool,
    scene_requests: Vec<SceneRequest>,
    settings: LabSettings,
    revision: u64,
}

impl Lab {
    const PALETTE_DEBOUNCE_MILLISECONDS: u64 = 300;
    const SUBSTANCE_LIMIT: usize = 8;
    const ELEMENT_LIMIT: usize = 3;
    const REACTION_LIMIT: usize = 3;
    const MOLECULE_LIMIT: usize = 5;
    const SOURCE_CODE_URL: &str = "https://github.com/Serhii-beep/ReactionLab";
    const BYTES_PER_MEGABYTE: f64 = 1024.0 * 1024.0;
    const SECONDS_PER_MINUTE: u64 = 60;

    pub(crate) fn new(proxy: &EventLoopProxy<AppEvent>) -> Self {
        let settings = LabSettings::load();
        let language = settings.language().unwrap_or_else(Language::of_system);
        let mut catalog = Catalog::start(proxy, language);
        let mut palette_listing = SubstanceListing::new(ListingKind::Palette);

        palette_listing.show(&mut catalog, String::new(), None);

        Self {
            messages: Messages::new(language),
            catalog,
            workspace: Workspace::new(),
            palette_listing,
            element_listing: SubstanceListing::new(ListingKind::Element),
            reactions: ReactionMatches::new(),
            conditions: LabConditions::standard(),
            analysis: ConditionsAnalysis::new(),
            engine: Engine::start(proxy),
            run: ReactionRun::new(),
            prediction: BenchPrediction::new(),
            builder: MoleculeBuilder::new(),
            molecules: UserMolecules::load(),
            builder_hovered: None,
            toasts: Toasts::new(),
            updates: Updates::start(proxy),
            app_about_open: false,
            palette_open: false,
            palette_query: String::new(),
            palette_active: None,
            reactions_open: false,
            table_open: false,
            table_element: None,
            about_open: false,
            about_substance_id: None,
            conditions_open: false,
            reaction_menu: SelectMenu::default(),
            language_menu_open: false,
            theme_menu_open: false,
            theme_choice: settings.theme(),
            hovered: None,
            clicked_unit_id: None,
            stocking_reaction_id: None,
            announcement: String::new(),
            scrub_hover: None,
            requested_selection: None,
            palette_search_due: None,
            palette_identities: Vec::new(),
            stock_pending: Vec::new(),
            adding_pending: Vec::new(),
            reduced_motion: false,
            buildable: Some(Vec::new()),
            announced_builder: String::new(),
            previous_bench: Vec::new(),
            announced_reactions: String::new(),
            catalog_notice: None,
            offline_notice: None,
            update_notice: None,
            update_notice_hidden: false,
            scene_requests: Vec::new(),
            settings,
            revision: 0,
        }
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }

    pub(crate) fn language(&self) -> Language {
        self.messages.language()
    }

    pub(crate) fn text(&self, key: &str) -> String {
        self.messages.text(key)
    }

    pub(crate) fn format(&self, key: &str, arguments: &[(&str, MessageArgument)]) -> String {
        self.messages.format(key, arguments)
    }

    pub(crate) fn selected_id(&self) -> Option<&str> {
        self.requested_selection.as_deref().filter(|id| self.workspace.count_of(id) > 0)
    }

    pub(crate) fn take_scene_requests(&mut self) -> Vec<SceneRequest> {
        std::mem::take(&mut self.scene_requests)
    }

    pub(crate) fn scored_reactions(&self) -> Vec<ScoredReaction> {
        self.reactions.scored(&self.workspace.counts())
    }

    pub(crate) fn ready_count(&self) -> usize {
        self.analysis.runnable_count(&self.scored_reactions(), self.conditions)
    }

    pub(crate) fn run_active(&self) -> bool {
        self.run.active()
    }

    pub(crate) fn builder_active(&self) -> bool {
        self.builder.open
    }

    pub(crate) fn builder_single_keys(&self) -> bool {
        self.settings.builder_keys.as_deref() != Some("off")
    }

    pub(crate) fn buildable_elements(&self) -> Vec<ElementSummary> {
        let mut elements: Vec<ElementSummary> = self
            .catalog
            .elements()
            .iter()
            .filter(|element| self.buildable.as_ref().is_some_and(|buildable| buildable.contains(&element.symbol)))
            .cloned()
            .collect();

        elements.sort_by_key(|element| element.atomic_number);

        elements
    }

    pub(crate) fn builder_point_group(&self) -> Option<String> {
        if !self.builder.complete() {
            return None;
        }

        self.builder.analysis.placed.as_ref()?.point_group.as_ref().map(|group| group.schoenflies.clone())
    }

    pub(crate) fn builder_busy(&self) -> bool {
        !self.builder.analysis.up_to_date(self.builder.editor.sketch()) || self.builder.catalog.matching
    }

    pub(crate) fn builder_status(&self) -> Option<BuilderStatus> {
        let editor = &self.builder.editor;

        BuilderStatus::of(
            editor.is_empty(),
            self.builder.description(),
            self.builder.analysis.failure.is_some() || self.buildable.is_none(),
            editor.connected(),
        )
    }

    pub(crate) fn builder_hover(&mut self, target: Option<BuilderTarget>) -> bool {
        if target == self.builder_hovered {
            return false;
        }

        self.builder_hovered = target;
        self.revision += 1;

        true
    }

    pub(crate) fn builder_click(&mut self, target: Option<BuilderTarget>, additive: bool) {
        let sketch = self.builder.editor.sketch().clone();
        let editor = &mut self.builder.editor;

        match target {
            None => editor.clear_selection(),
            Some(BuilderTarget::Atom(key)) => {
                if let Some(atom) = sketch.index_of_key(key) {
                    editor.pick_atom(atom, additive);
                }
            }
            Some(BuilderTarget::OpenValence { owner_key, .. }) => {
                let up_to_date = self.builder.analysis.up_to_date(&sketch);

                if let Some(owner) = sketch.index_of_key(owner_key).filter(|_| up_to_date) {
                    let element = self.builder.element.clone();

                    self.builder.editor.attach_to(owner, &element);
                }
            }
            Some(BuilderTarget::Bond(from_key, to_key)) => {
                if let (Some(from), Some(to)) = (sketch.index_of_key(from_key), sketch.index_of_key(to_key)) {
                    editor.pick_bond(from, to);
                }
            }
        }

        self.settle();
    }

    pub(crate) fn energy_diagram_open(&self) -> bool {
        self.settings.energy_diagram.as_deref() != Some("closed")
    }

    pub(crate) fn set_reduced_motion(&mut self, reduced_motion: bool) {
        self.reduced_motion = reduced_motion;
    }

    pub(crate) fn observe_run(&mut self, elapsed_seconds: f64, finished: bool) -> bool {
        let ticked = self.run.tick(elapsed_seconds);

        if finished {
            let status = self.run.status;

            if let Some(outcome) = self.run.mark_finished() {
                self.workspace.apply_outcome(&outcome);
                self.run.remember_committed(self.workspace.entries().to_vec());
                self.settle();

                return true;
            }

            if self.run.status != status {
                self.revision += 1;

                return true;
            }
        }

        if ticked {
            self.revision += 1;
        }

        ticked
    }

    pub(crate) fn conditions_reaction(&self) -> Option<ReactionSummary> {
        let scored = self.scored_reactions();

        self.analysis.focused_reaction(&scored).cloned()
    }

    pub(crate) fn conditions_focused(&self, reaction: &ReactionSummary) -> Option<FocusedConditions> {
        self.analysis.focused.clone().filter(|focused| focused.reaction.id == reaction.id)
    }

    pub(crate) fn conditions_label(&self) -> String {
        if self.conditions.is_standard() {
            return self.text("app.conditions");
        }

        self.format(
            "app.conditionsValue",
            &[
                ("celsius", self.conditions.celsius().into()),
                ("atmospheres", ConditionsFormat::atmospheres(self.conditions.kilopascals, self.language()).into()),
            ],
        )
    }

    pub(crate) fn reaction_menu_labels(&self) -> (Vec<String>, Option<usize>) {
        let scored = self.scored_reactions();
        let focused = self.analysis.focused_reaction(&scored).map(|reaction| reaction.id.clone());
        let labels = scored.iter().map(|entry| entry.reaction.name.clone()).collect();
        let selected = scored.iter().position(|entry| Some(&entry.reaction.id) == focused.as_ref());

        (labels, selected)
    }

    pub(crate) fn state_overrides(&self) -> HashMap<String, MatterState> {
        LabStates::overrides(self.catalog.details(), self.catalog.elements(), self.conditions)
    }

    pub(crate) fn bench_ambient(&self) -> BenchAmbient {
        if self.builder.open {
            return BenchAmbient::room();
        }

        let overrides = self.state_overrides();

        BenchAmbient {
            kelvin: self.conditions.kelvin,
            phase_by_substance_id: self
                .catalog
                .details()
                .values()
                .map(|detail| {
                    let state = overrides.get(&detail.id).copied().or(detail.state_at_room_temperature);

                    (detail.id.clone(), BenchUnits::phase_of(state))
                })
                .collect(),
        }
    }

    pub(crate) fn hud_substance(&self) -> Option<&SubstanceSummary> {
        let substance_id = self.selected_id().or(self.hovered.as_ref().map(|hovered| hovered.substance_id.as_str()))?;

        self.workspace.entries().iter().find(|item| item.substance.id == substance_id).map(|item| &item.substance)
    }

    pub(crate) fn periodic_cells(&self) -> Vec<PeriodicCell> {
        PeriodicCell::place(self.catalog.elements())
    }

    pub(crate) fn table_selection(&self) -> Option<&ElementSummary> {
        self.table_element.as_deref().and_then(|symbol| self.catalog.element(symbol))
    }

    pub(crate) fn palette_options(&self) -> Vec<PaletteOption> {
        let needle = self.palette_query.trim().to_lowercase();
        let actions = self.text("lab.palette.actions");
        let substances = self.text("lab.palette.substances");
        let elements = self.text("lab.palette.elements");
        let reactions = self.text("lab.palette.reactions");
        let molecules = self.text("lab.palette.molecules");
        let mut options: Vec<PaletteOption> = self
            .molecules
            .molecules
            .iter()
            .filter(|molecule| {
                molecule.name.to_lowercase().contains(&needle)
                    || molecule.hill_formula.to_lowercase().starts_with(&needle)
            })
            .take(Self::MOLECULE_LIMIT)
            .map(|molecule| PaletteOption {
                label: format!("{} {}", molecule.hill_formula, molecule.name),
                group: molecules.clone(),
                choice: PaletteChoice::Molecule(molecule.clone()),
            })
            .collect();

        options.extend(
            [
                (PaletteChoice::Build, self.text("lab.palette.build")),
                (PaletteChoice::Conditions, self.text("lab.palette.conditions")),
            ]
            .into_iter()
            .filter(|(_, label)| needle.is_empty() || label.to_lowercase().contains(&needle))
            .map(|(choice, label)| PaletteOption { label, group: actions.clone(), choice }),
        );

        if !needle.is_empty() {
            let updatable = self.updates.support() == UpdateSupport::Updatable;

            options.extend(
                [
                    (PaletteChoice::AppAbout, self.text("lab.palette.about"), self.text("lab.palette.aboutTerms")),
                    (
                        PaletteChoice::CheckForUpdates,
                        self.text("lab.palette.checkUpdates"),
                        self.text("lab.palette.updateTerms"),
                    ),
                ]
                .into_iter()
                .filter(|(choice, _, _)| updatable || *choice != PaletteChoice::CheckForUpdates)
                .filter(|(_, label, terms)| {
                    label.to_lowercase().contains(&needle)
                        || terms.to_lowercase().split_whitespace().any(|term| term.starts_with(&needle))
                })
                .map(|(choice, label, _)| PaletteOption { label, group: actions.clone(), choice }),
            );
        }

        options.extend(self.palette_listing.items().iter().take(Self::SUBSTANCE_LIMIT).map(|substance| {
            PaletteOption {
                label: format!("{} {}", substance.formula, substance.name),
                group: substances.clone(),
                choice: PaletteChoice::Substance(substance.clone()),
            }
        }));

        if !needle.is_empty() {
            options.extend(
                self.catalog
                    .elements()
                    .iter()
                    .filter(|element| {
                        element.symbol.to_lowercase() == needle || element.name.to_lowercase().starts_with(&needle)
                    })
                    .take(Self::ELEMENT_LIMIT)
                    .map(|element| PaletteOption {
                        label: format!("{} {}", element.symbol, element.name),
                        group: elements.clone(),
                        choice: PaletteChoice::Element(element.clone()),
                    }),
            );
            options.extend(
                self.scored_reactions()
                    .into_iter()
                    .map(|scored| scored.reaction)
                    .filter(|reaction| Self::reaction_matches(reaction, &needle))
                    .take(Self::REACTION_LIMIT)
                    .map(|reaction| PaletteOption {
                        label: reaction.name.clone(),
                        group: reactions.clone(),
                        choice: PaletteChoice::Reaction(reaction),
                    }),
            );
        }

        options
    }

    pub(crate) fn palette_empty_text(&self) -> String {
        if self.palette_listing.unavailable() || self.catalog.failed() {
            self.text("lab.palette.unavailable")
        } else {
            self.text("lab.palette.empty")
        }
    }

    pub(crate) fn palette_busy(&self) -> bool {
        self.palette_listing.is_loading() || self.catalog.is_loading()
    }

    pub(crate) fn dark(&self, system_dark: bool) -> bool {
        match self.theme_choice {
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
            ThemeChoice::System => system_dark,
        }
    }

    pub(crate) fn next_deadline(&self) -> Option<Instant> {
        [
            self.palette_search_due,
            self.catalog.next_deadline(),
            self.toasts.next_deadline(),
            self.analysis.next_deadline(),
            self.builder.catalog.next_deadline(),
            self.updates.next_deadline(),
            self.checked_label_due(),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    pub(crate) fn tick(&mut self, now: Instant) -> bool {
        let mut changed = false;

        if self.palette_search_due.is_some_and(|due| due <= now) {
            self.palette_search_due = None;
            self.search_palette();
            changed = true;
        }

        self.catalog.tick(now);

        if self.updates.tick(now, self.catalog.offline()) {
            self.notice_updates();
            changed = true;
        }

        changed |= self.checked_label_due().is_some_and(|due| due <= now);
        changed |= self.analysis.tick(&mut self.engine, now);

        if self.builder.catalog.next_deadline().is_some_and(|due| due <= now) {
            self.builder.catalog.tick(&mut self.engine, now);
            changed = true;
        }
        changed |= self.toasts.expire(now);
        changed |= self.drain_catalog();

        if changed {
            self.settle();
        }

        changed
    }

    pub(crate) fn window_focused(&mut self) {
        self.catalog.reload();
        self.drain_catalog();
        self.settle();
    }

    pub(crate) fn receive(&mut self, reply: CatalogReply) {
        self.catalog.receive(reply);
        self.drain_catalog();
        self.settle();
    }

    pub(crate) fn receive_update(&mut self, reply: UpdateReply) {
        let offered = matches!(reply, UpdateReply::Checked(Ok(Some(_))));
        let before = std::mem::discriminant(self.updates.state());

        if !self.updates.receive(reply) {
            return;
        }

        if offered || std::mem::discriminant(self.updates.state()) != before {
            self.update_notice_hidden = false;
        }

        self.notice_updates();
        self.revision += 1;
    }

    pub(crate) fn receive_engine(&mut self, reply: EngineReply) {
        for (topic, answer) in self.engine.receive(reply) {
            match topic {
                EngineTopic::Verdicts { .. } | EngineTopic::Focus { .. } => {
                    self.analysis.receive(topic, answer);
                }
                EngineTopic::Prediction { generation } => self.prediction.receive(generation, answer),
                EngineTopic::SketchDescription { generation } => {
                    self.builder.analysis.receive(generation, answer, &mut self.engine);
                }
                EngineTopic::SketchKey { generation } => {
                    self.builder.catalog.receive_key(generation, answer, &mut self.catalog);
                }
            }
        }

        self.settle();
    }

    pub(crate) fn hover(&mut self, hovered: Option<HoveredUnit>) -> bool {
        if hovered == self.hovered {
            return false;
        }

        self.hovered = hovered;
        self.revision += 1;

        true
    }

    pub(crate) fn click_unit(&mut self, picked: Option<HoveredUnit>) {
        match picked {
            Some(unit) => {
                self.clicked_unit_id = Some(unit.unit_id);
                self.toggle_selection(&unit.substance_id);
            }
            None => self.requested_selection = None,
        }

        self.settle();
    }

    pub(crate) fn double_click_unit(&mut self, picked: Option<HoveredUnit>) {
        match picked {
            Some(unit) => {
                self.clicked_unit_id = Some(unit.unit_id.clone());

                if self.selected_id() != Some(unit.substance_id.as_str()) {
                    self.toggle_selection(&unit.substance_id);
                }

                self.scene_requests.push(SceneRequest::FocusUnit(unit.unit_id));
            }
            None => self.scene_requests.push(SceneRequest::Fit),
        }

        self.settle();
    }

    pub(crate) fn update(&mut self, message: LabMessage) {
        match message {
            LabMessage::OpenPalette => self.palette_open = true,
            LabMessage::ClosePalette => self.close_palette(),
            LabMessage::PaletteQueryChanged(query) => {
                self.palette_query = query;
                self.palette_search_due =
                    Some(Instant::now() + Duration::from_millis(Self::PALETTE_DEBOUNCE_MILLISECONDS));
            }
            LabMessage::PaletteStep(direction) => self.step_palette(direction),
            LabMessage::PaletteFirst => self.palette_active = (!self.palette_options().is_empty()).then_some(0),
            LabMessage::PaletteLast => self.palette_active = self.palette_options().len().checked_sub(1),
            LabMessage::PalettePickActive => {
                if let Some(index) = self.palette_active {
                    self.pick_palette(index);
                }
            }
            LabMessage::PalettePick(index) => self.pick_palette(index),
            LabMessage::PaletteHover(index) => self.palette_active = Some(index),
            LabMessage::ToggleTable => {
                if self.table_open {
                    self.table_open = false;
                } else {
                    self.open_table(None);
                }
            }
            LabMessage::OpenTable => self.open_table(None),
            LabMessage::CloseTable => self.table_open = false,
            LabMessage::PickElement(symbol) => self.table_element = Some(symbol),
            LabMessage::StepElement(step) => self.step_element(step),
            LabMessage::MoreElementSubstances => self.element_listing.more(&mut self.catalog),
            LabMessage::AddSubstance(substance) => self.workspace.add(substance),
            LabMessage::OpenReactions => self.open_reactions(),
            LabMessage::CloseReactions => self.reactions_open = false,
            LabMessage::RetryReactions => {
                if self.catalog.failed() {
                    self.catalog.reload();
                } else {
                    self.reactions.match_bench(
                        &mut self.catalog,
                        &Self::catalog_ids_of(&self.workspace.substance_ids()),
                        true,
                    );
                }
            }
            LabMessage::AddMissing(reaction_id) => self.add_missing(&reaction_id),
            LabMessage::CloseAbout => self.about_open = false,
            LabMessage::RetryAbout => {
                if let Some(substance_id) = self.about_substance_id.clone() {
                    self.catalog.retry_detail(&substance_id);
                }
            }
            LabMessage::ToggleLanguageMenu => {
                self.language_menu_open = !self.language_menu_open;
                self.theme_menu_open = false;
            }
            LabMessage::PickLanguage(language) => self.use_language(language),
            LabMessage::ToggleThemeMenu => {
                self.theme_menu_open = !self.theme_menu_open;
                self.language_menu_open = false;
            }
            LabMessage::PickTheme(choice) => {
                self.theme_choice = choice;
                self.settings.theme = Some(choice.key().to_string());
                self.settings.save();
            }
            LabMessage::CloseMenus => {
                self.language_menu_open = false;
                self.theme_menu_open = false;
            }
            LabMessage::Undo => self.workspace.undo(),
            LabMessage::Redo => self.workspace.redo(),
            LabMessage::ClearBench => self.workspace.clear(),
            LabMessage::FitView => self.scene_requests.push(SceneRequest::Fit),
            LabMessage::ToggleSelection(substance_id) => self.toggle_selection(&substance_id),
            LabMessage::RemoveOne(substance_id) => self.workspace.remove_one(&substance_id),
            LabMessage::FocusAnchored => {
                if let Some(unit_id) = self.hud_unit_id() {
                    self.scene_requests.push(SceneRequest::FocusUnit(unit_id));
                }
            }
            LabMessage::AboutAnchored => {
                if let Some(substance_id) = self.hud_substance().map(|substance| substance.id.clone()) {
                    self.open_about(substance_id);
                }
            }
            LabMessage::AddAnchored => {
                if let Some(substance) = self.hud_substance().cloned() {
                    self.workspace.add(substance);
                }
            }
            LabMessage::RemoveAnchored => {
                if let Some(substance_id) = self.hud_substance().map(|substance| substance.id.clone()) {
                    self.workspace.remove_one(&substance_id);
                }
            }
            LabMessage::Deselect => self.requested_selection = None,
            LabMessage::DismissToast(id) => {
                if self.update_notice == Some(id) {
                    self.update_notice = None;
                    self.update_notice_hidden = true;
                }

                self.toasts.dismiss(id);
            }
            LabMessage::Dismiss => self.dismiss(),
            LabMessage::RemoveSelected => {
                if let Some(substance_id) = self.selected_id().map(str::to_string) {
                    self.workspace.remove_one(&substance_id);
                }
            }
            LabMessage::CloseConditions => self.close_conditions(),
            LabMessage::ToggleConditions => {
                if self.conditions_open {
                    self.close_conditions();
                } else {
                    self.open_conditions();
                }
            }
            LabMessage::SetCelsius(celsius) => {
                self.conditions.set_kelvin(celsius + LabConditions::KELVIN_AT_ZERO_CELSIUS);
            }
            LabMessage::SetPressureStop(stop) => {
                let index =
                    (stop.round().max(0.0) as usize).min(ConditionsFormat::PRESSURE_STOPS_ATMOSPHERES.len() - 1);

                self.conditions.set_kilopascals(
                    ConditionsFormat::PRESSURE_STOPS_ATMOSPHERES[index] * LabConditions::STANDARD_KILOPASCALS,
                );
            }
            LabMessage::ResetConditions => self.conditions = LabConditions::standard(),
            LabMessage::UseCatalogConditions => self.use_catalog_conditions(),
            LabMessage::ReactionMenu(action) => self.pick_reaction_menu(action),
            LabMessage::StudyConditions(reaction_id) => {
                self.analysis.focused_reaction_id = Some(reaction_id);
                self.open_conditions();
            }
            LabMessage::ApplyFix(fix) => match fix.kind {
                ConditionsFixKind::Standard => self.conditions = LabConditions::standard(),
                ConditionsFixKind::Heat | ConditionsFixKind::Cool => self.conditions.set_kelvin(fix.kelvin),
            },
            LabMessage::AddOneOf { substance_id, name } => self.add_one_of(substance_id, name),
            LabMessage::RunReaction(reaction_id) => self.start_run(&reaction_id),
            LabMessage::TogglePause => self.run.toggle_pause(),
            LabMessage::RestartRun => self.run.restart(),
            LabMessage::ReplayRun => self.run.replay(),
            LabMessage::StopRun => self.run.stop(),
            LabMessage::StepRun(step) => self.run.step_to(step),
            LabMessage::Scrub { seconds, phase } => match phase {
                SlidePhase::Start => {
                    self.run.begin_scrub();
                    self.run.seek(seconds);
                }
                SlidePhase::Move => self.run.seek(seconds),
                SlidePhase::End => {
                    self.run.seek(seconds);
                    self.run.end_scrub();
                }
            },
            LabMessage::SeekRun(seconds) => self.run.seek(seconds),
            LabMessage::ScrubHover(fraction) => self.scrub_hover = fraction,
            LabMessage::OpenBuilder => self.open_builder(),
            LabMessage::CloseBuilder => self.builder.open = false,
            LabMessage::ToggleBuilder => {
                if self.builder.open {
                    self.builder.open = false;
                } else {
                    self.open_builder();
                }
            }
            LabMessage::BuilderAddElement(symbol) => {
                self.builder.element = symbol.clone();
                self.builder.editor.add(&symbol);
            }
            LabMessage::BuilderBondOrder(order) => self.builder.editor.set_bond_order(order),
            LabMessage::BuilderToggleConnect => {
                if self.builder.editor.connecting() {
                    self.builder.editor.stop_connecting();
                } else {
                    self.builder.editor.start_connecting();
                }
            }
            LabMessage::BuilderChargeShift(delta) => {
                let editor = &self.builder.editor;

                if let Some(atom) = crate::selected_atom_summary::SelectedAtomSummary::of(
                    editor.selected_atom(),
                    editor.sketch(),
                    self.builder.analysis.placed.as_ref(),
                ) {
                    self.builder.editor.set_formal_charge(Some(atom.formal_charge + delta));
                }
            }
            LabMessage::BuilderChargeAuto => self.builder.editor.set_formal_charge(None),
            LabMessage::BuilderDelete => self.builder.editor.remove_selected(),
            LabMessage::BuilderToggleSingleKeys => {
                let enabled = !self.builder_single_keys();

                self.settings.builder_keys = Some(if enabled { "on" } else { "off" }.to_string());
                self.settings.save();
            }
            LabMessage::BuilderUndo => self.builder.editor.undo(),
            LabMessage::BuilderRedo => self.builder.editor.redo(),
            LabMessage::BuilderNew => self.builder.start_new(),
            LabMessage::BuilderFillHydrogens => self.builder.fill_hydrogens(),
            LabMessage::BuilderToggleSymmetry => self.builder.show_symmetry = !self.builder.show_symmetry,
            LabMessage::BuilderRename(name) => self.builder.rename(name),
            LabMessage::BuilderSave => {
                if let Some(outcome) = self.builder.save(&mut self.molecules) {
                    self.report_saved(outcome.molecule.name, outcome.stored);
                }
            }
            LabMessage::BuilderForget => {
                if let Some(molecule) = self.builder.forget(&mut self.molecules) {
                    let text = self.format("lab.builder.forgotten", &[("name", molecule.name.into())]);

                    self.toasts.show(ToastTone::Info, text, None, false);
                }
            }
            LabMessage::BuilderPlace => {
                if let Some((outcome, substance, detail)) = self.builder.place(&mut self.molecules) {
                    if let Some(detail) = detail {
                        self.catalog.remember_detail(detail);
                    }

                    self.workspace.add(substance);

                    if !outcome.stored {
                        self.report_saved(outcome.molecule.name, false);
                    }
                }
            }
            LabMessage::BuilderStepSelection(step) => self.builder.editor.step_selection(step),
            LabMessage::BuilderLink => self.builder.editor.link(),
            LabMessage::BuilderEscape => self.builder_escape(),
            LabMessage::ToggleEnergyDiagram => {
                self.settings.energy_diagram =
                    Some(if self.energy_diagram_open() { "closed" } else { "open" }.to_string());
                self.settings.save();
            }
            LabMessage::CloseAppAbout => self.app_about_open = false,
            LabMessage::CheckForUpdates => {
                self.update_notice_hidden = false;
                self.updates.check(UpdateCheckKind::Manual);
            }
            LabMessage::InstallUpdate => {
                self.update_notice_hidden = false;
                self.updates.install();
            }
            LabMessage::RestartToUpdate => self.updates.restart(),
            LabMessage::OpenNotices => {
                if let Some(notices) = ThirdPartyNotices::path() {
                    drop(open::that_detached(notices));
                }
            }
            LabMessage::OpenSourceCode => drop(open::that_detached(Self::SOURCE_CODE_URL)),
        }

        self.notice_updates();
        self.drain_catalog();
        self.settle();
    }

    pub(crate) fn checked_minutes(&self) -> Option<u64> {
        self.updates.checked_at().map(|checked_at| checked_at.elapsed().as_secs() / Self::SECONDS_PER_MINUTE)
    }

    pub(crate) fn megabytes(&self, bytes: u64) -> String {
        DecimalFormat::format(bytes as f64 / Self::BYTES_PER_MEGABYTE, 1, 1, self.language())
    }

    pub(crate) fn hud_unit_id(&self) -> Option<String> {
        let Some(selected) = self.selected_id() else {
            return self.hovered.as_ref().map(|hovered| hovered.unit_id.clone());
        };
        let copies = self.workspace.count_of(selected).min(BenchUnits::MAX_COPIES);
        let clicked = self.clicked_unit_id.clone().filter(|unit_id| {
            unit_id.rsplit_once('#').is_some_and(|(substance_id, copy)| {
                substance_id == selected && copy.parse::<u32>().is_ok_and(|copy| copy < copies)
            })
        });

        clicked.or_else(|| Some(format!("{selected}#0")))
    }

    fn reaction_matches(reaction: &ReactionSummary, needle: &str) -> bool {
        reaction.name.to_lowercase().contains(needle)
            || reaction.participants.iter().any(|participant| participant.formula.to_lowercase().starts_with(needle))
    }

    fn close_palette(&mut self) {
        self.palette_open = false;

        if !self.palette_query.is_empty() {
            self.palette_query.clear();
            self.palette_search_due = Some(Instant::now() + Duration::from_millis(Self::PALETTE_DEBOUNCE_MILLISECONDS));
        }
    }

    fn search_palette(&mut self) {
        let term = SearchKey::term_of(&self.palette_query).unwrap_or_default();

        self.palette_listing.show(&mut self.catalog, term, None);
    }

    fn step_palette(&mut self, direction: isize) {
        let count = self.palette_options().len();

        if count == 0 {
            self.palette_active = None;
            return;
        }

        self.palette_active = Some(match self.palette_active {
            Some(index) => (index as isize + direction).rem_euclid(count as isize) as usize,
            None if direction > 0 => 0,
            None => count - 1,
        });
    }

    fn pick_palette(&mut self, index: usize) {
        let Some(option) = self.palette_options().into_iter().nth(index) else {
            return;
        };

        match option.choice {
            PaletteChoice::Substance(substance) => {
                self.workspace.add(substance);
                self.close_palette();
            }
            PaletteChoice::Element(element) => {
                self.close_palette();
                self.open_table(Some(element.symbol));
            }
            PaletteChoice::Reaction(_) => {
                self.close_palette();
                self.open_reactions();
            }
            PaletteChoice::Build => {
                self.close_palette();
                self.open_builder();
            }
            PaletteChoice::Molecule(molecule) => {
                self.close_palette();
                self.builder.open_molecule(&molecule);
                self.open_builder();
            }
            PaletteChoice::Conditions => {
                self.close_palette();
                self.open_conditions();
            }
            PaletteChoice::AppAbout => {
                self.close_palette();
                self.open_app_about();
            }
            PaletteChoice::CheckForUpdates => {
                self.close_palette();
                self.open_app_about();
                self.update_notice_hidden = false;
                self.updates.check(UpdateCheckKind::Manual);
            }
        }
    }

    fn open_table(&mut self, symbol: Option<String>) {
        if symbol.is_some() {
            self.table_element = symbol;
        }

        self.reactions_open = false;
        self.about_open = false;
        self.app_about_open = false;
        self.close_conditions();
        self.table_open = true;
    }

    fn open_reactions(&mut self) {
        self.table_open = false;
        self.about_open = false;
        self.app_about_open = false;
        self.close_conditions();
        self.reactions_open = true;
    }

    fn open_about(&mut self, substance_id: String) {
        self.about_substance_id = Some(substance_id);
        self.reactions_open = false;
        self.table_open = false;
        self.app_about_open = false;
        self.close_conditions();
        self.about_open = true;
    }

    fn open_app_about(&mut self) {
        self.reactions_open = false;
        self.table_open = false;
        self.about_open = false;
        self.close_conditions();
        self.app_about_open = true;
    }

    fn open_conditions(&mut self) {
        self.reactions_open = false;
        self.table_open = false;
        self.about_open = false;
        self.app_about_open = false;
        self.conditions_open = true;
    }

    fn close_conditions(&mut self) {
        self.conditions_open = false;
        self.reaction_menu = SelectMenu::default();
    }

    fn dismiss(&mut self) {
        self.run.stop();
        self.builder.open = false;
        self.requested_selection = None;
        self.reactions_open = false;
        self.table_open = false;
        self.about_open = false;
        self.app_about_open = false;
        self.close_conditions();
        self.language_menu_open = false;
        self.theme_menu_open = false;
    }

    fn pick_reaction_menu(&mut self, action: crate::select_action::SelectAction) {
        let (labels, selected) = self.reaction_menu_labels();

        if let Some(index) = self.reaction_menu.act(action, &labels, selected) {
            let scored = self.scored_reactions();

            self.analysis.focused_reaction_id = scored.get(index).map(|entry| entry.reaction.id.clone());
        }
    }

    fn use_catalog_conditions(&mut self) {
        let Some(reaction) = self.conditions_reaction() else {
            return;
        };

        if let Some(kelvin) = reaction.temperature_kelvin {
            self.conditions.set_kelvin(kelvin);
        }

        if let Some(kilopascals) = reaction.pressure_kilopascals {
            self.conditions.set_kilopascals(kilopascals);
        }
    }

    fn add_one_of(&mut self, substance_id: String, name: String) {
        if let Some(present) = self.workspace.entries().iter().find(|item| item.substance.id == substance_id) {
            let substance = present.substance.clone();

            self.workspace.add(substance);

            return;
        }

        self.catalog.ensure_detail(&substance_id);
        self.adding_pending.push((substance_id, name));
    }

    fn start_run(&mut self, reaction_id: &str) {
        let scored = self.scored_reactions();
        let Some(reaction) = scored.iter().map(|entry| &entry.reaction).find(|reaction| reaction.id == reaction_id)
        else {
            return;
        };
        let blocked = self.analysis.verdict_of(reaction_id, self.conditions).is_none_or(|verdict| verdict.blocks_run);

        if self.run.active() || blocked || !Readiness::of(reaction, &self.workspace.counts()).runnable {
            return;
        }

        let reaction = reaction.clone();

        self.reactions_open = false;
        self.table_open = false;
        self.about_open = false;
        self.app_about_open = false;
        self.close_conditions();
        self.run.prepare(&reaction, self.conditions, self.reduced_motion);

        for product_id in ReactionOutcome::product_ids_of(&reaction) {
            self.catalog.ensure_detail(&product_id);
        }
    }

    fn settle_run(&mut self) {
        if self.run.status == RunStatus::Preparing
            && let Some(reaction) = self.run.reaction.clone()
        {
            let product_ids = ReactionOutcome::product_ids_of(&reaction);

            if product_ids.iter().any(|product_id| self.catalog.detail_failed(product_id)) {
                self.run.fail();
            } else if let Some(products) = product_ids
                .iter()
                .map(|product_id| self.catalog.detail(product_id).map(|detail| detail.summary()))
                .collect::<Option<Vec<_>>>()
            {
                let outcome = ReactionOutcome::of(&reaction, &products);
                let entries_after = outcome.applied_to(self.workspace.entries());
                let overrides = self.state_overrides();
                let script = ReactionScriptBuilder {
                    entries_before: self.workspace.entries(),
                    entries_after: &entries_after,
                    details: self.catalog.details(),
                    elements: self.catalog.elements(),
                    ambient_kelvin: self.run.conditions.kelvin,
                    states_by_substance_id: &overrides,
                }
                .build(&reaction, &self.run.timeline);

                self.run.begin(Arc::new(script), outcome);
            }
        }

        for event in self.run.take_events() {
            match event {
                RunEvent::Started(name) => {
                    self.announcement = self.format("lab.announce.runStarted", &[("name", name.into())]);
                }
                RunEvent::Finished(name) => {
                    self.announcement = self.format("lab.announce.runFinished", &[("name", name.into())]);
                }
                RunEvent::Failed => {
                    self.toasts.show(
                        ToastTone::Danger,
                        self.text("lab.run.failed"),
                        Some(self.text("lab.run.failedDetail")),
                        false,
                    );
                }
            }
        }
    }

    fn settle_adding(&mut self) {
        let mut waiting = Vec::new();

        for (substance_id, name) in std::mem::take(&mut self.adding_pending) {
            if let Some(detail) = self.catalog.detail(&substance_id) {
                let substance = detail.summary();

                self.workspace.add(substance);
            } else if self.catalog.detail_failed(&substance_id) {
                let text = self.format("lab.conditions.equilibrium.addFailed", &[("name", name.into())]);

                self.toasts.show(ToastTone::Danger, text, None, false);
            } else {
                waiting.push((substance_id, name));
            }
        }

        self.adding_pending = waiting;
    }

    fn toggle_selection(&mut self, substance_id: &str) {
        self.requested_selection = if self.requested_selection.as_deref() == Some(substance_id) {
            None
        } else {
            Some(substance_id.to_string())
        };

        if let Some(item) =
            self.workspace.entries().iter().find(|item| Some(item.substance.id.as_str()) == self.selected_id())
        {
            self.announcement = self.format("lab.announce.selected", &[("name", item.substance.name.clone().into())]);
        }
    }

    fn step_element(&mut self, step: GridStep) {
        let cells = self.periodic_cells();
        let current = self
            .table_element
            .as_deref()
            .and_then(|symbol| cells.iter().find(|cell| cell.symbol == symbol))
            .or_else(|| cells.first());

        if let Some(target) = current.and_then(|current| PeriodicCell::neighbor(&cells, current, step)) {
            self.table_element = Some(target.symbol.clone());
        }
    }

    fn use_language(&mut self, language: Language) {
        self.language_menu_open = false;

        if language == self.language() {
            return;
        }

        self.messages.set_language(language);
        self.catalog.set_language(language);
        self.settings.language = Some(language.code().to_string());
        self.settings.save();
        self.palette_listing.restart(&mut self.catalog);
        self.element_listing.restart(&mut self.catalog);
        self.reactions.match_bench(&mut self.catalog, &Self::catalog_ids_of(&self.workspace.substance_ids()), true);
    }

    fn add_missing(&mut self, reaction_id: &str) {
        let Some(scored) = self.scored_reactions().into_iter().find(|scored| scored.reaction.id == reaction_id) else {
            return;
        };

        self.stocking_reaction_id = Some(reaction_id.to_string());
        self.stock_pending = scored.readiness.missing;

        for missing in &self.stock_pending {
            self.catalog.ensure_detail(&missing.substance_id);
        }
    }

    fn settle_stock(&mut self) {
        if self.stocking_reaction_id.is_none() {
            return;
        }

        if self.stock_pending.iter().any(|missing| self.catalog.detail_failed(&missing.substance_id)) {
            self.stocking_reaction_id = None;
            self.stock_pending.clear();
            self.toasts.show(ToastTone::Danger, self.text("lab.reactions.stockFailed"), None, false);

            return;
        }

        let portions: Option<Vec<WorkspaceItem>> = self
            .stock_pending
            .iter()
            .map(|missing| {
                self.catalog.detail(&missing.substance_id).map(|detail| WorkspaceItem {
                    substance: detail.summary(),
                    count: missing.required - missing.available,
                })
            })
            .collect();

        if let Some(portions) = portions {
            self.stocking_reaction_id = None;
            self.stock_pending.clear();
            self.workspace.add_portions(portions);
        }
    }

    fn drain_catalog(&mut self) -> bool {
        let mut changed = false;

        loop {
            let events = self.catalog.take_events();

            if events.is_empty() {
                return changed;
            }

            changed = true;

            for event in events {
                match event {
                    CatalogEvent::ReleaseChanged => {
                        self.palette_listing.restart(&mut self.catalog);
                        self.element_listing.restart(&mut self.catalog);
                    }
                    CatalogEvent::AvailabilityChanged | CatalogEvent::ConnectivityChanged => self.notice_catalog(),
                    CatalogEvent::ElementsChanged => self.load_engine(),
                    CatalogEvent::ReferenceChanged => {
                        self.buildable = self.catalog.reference().and_then(Self::buildable_symbols_of);
                        self.load_engine();
                    }
                    CatalogEvent::DetailsChanged => {}
                    CatalogEvent::Answered { topic, body } => self.answered(topic, Ok(body)),
                    CatalogEvent::Unanswered { topic, failure } => self.answered(topic, Err(failure)),
                }
            }
        }
    }

    fn catalog_ids_of(substance_ids: &[String]) -> Vec<String> {
        substance_ids.iter().filter(|id| !UserMolecules::is_user_molecule_id(id)).cloned().collect()
    }

    fn buildable_symbols_of(reference: &str) -> Option<Vec<String>> {
        let value: serde_json::Value = serde_json::from_str(reference).ok()?;
        let elements = value.get("atomic-geometry")?.get("elements")?.as_array()?;

        elements.iter().map(|element| element.get("symbol")?.as_str().map(str::to_string)).collect()
    }

    fn load_engine(&mut self) {
        if let Some(reference) = self.catalog.reference() {
            self.engine.load(self.catalog.elements(), reference);
        }
    }

    fn answered(&mut self, topic: AnswerTopic, body: Result<String, AnswerFailure>) {
        match topic {
            AnswerTopic::Substances { listing, generation } => {
                let page = body.and_then(|body| {
                    serde_json::from_str::<CursorPage<SubstanceSummary>>(&body).map_err(|_| AnswerFailure::Failed)
                });
                let listing = match listing {
                    ListingKind::Palette => &mut self.palette_listing,
                    ListingKind::Element => &mut self.element_listing,
                };

                listing.receive(generation, page);
            }
            AnswerTopic::Reactions { generation } => {
                let page = body.and_then(|body| {
                    serde_json::from_str::<CursorPage<ReactionSummary>>(&body).map_err(|_| AnswerFailure::Failed)
                });

                self.reactions.receive(generation, page);
            }
            AnswerTopic::Detail { .. } => {}
            AnswerTopic::ByStructure { generation } => {
                self.builder.catalog.receive_by_structure(generation, body, &mut self.catalog);
            }
            AnswerTopic::ByFormula { generation } => {
                self.builder.catalog.receive_by_formula(generation, body, &mut self.catalog);
            }
        }
    }

    fn notice_updates(&mut self) {
        let toast = if self.update_notice_hidden { None } else { self.update_toast() };

        match toast {
            Some(toast) => self.update_notice = Some(self.toasts.put(self.update_notice, toast)),
            None => {
                if let Some(notice) = self.update_notice.take() {
                    self.toasts.dismiss(notice);
                }
            }
        }
    }

    fn update_toast(&self) -> Option<Toast> {
        let version = |offer: &UpdateOffer| [("version", offer.version.clone().into())];

        match self.updates.state() {
            UpdateState::Available(offer) => Some(
                Toast::notice(
                    ToastTone::Info,
                    self.text("app.update.availableTitle"),
                    Some(self.format("app.update.availableDetail", &version(offer))),
                )
                .with_action(ToastAction {
                    name: "install",
                    label: self.text("app.update.install"),
                    variant: ButtonVariant::Primary,
                    message: LabMessage::InstallUpdate,
                })
                .with_dismiss_label(self.text("app.update.later")),
            ),
            UpdateState::Downloading { offer, received_bytes } => {
                let total = offer.download_bytes.max(*received_bytes).max(1);

                Some(
                    Toast::notice(
                        ToastTone::Info,
                        self.text("app.update.downloadingTitle"),
                        Some(self.format(
                            "app.update.downloadingDetail",
                            &[
                                ("received", self.megabytes(*received_bytes).into()),
                                ("total", self.megabytes(total).into()),
                            ],
                        )),
                    )
                    .with_progress(*received_bytes as f32 / total as f32)
                    .with_dismiss_label(self.text("app.update.hide")),
                )
            }
            UpdateState::Ready(offer) => Some(
                Toast::notice(
                    ToastTone::Success,
                    self.text("app.update.readyTitle"),
                    Some(self.format("app.update.readyDetail", &version(offer))),
                )
                .with_action(ToastAction {
                    name: "restart",
                    label: self.text("app.update.restart"),
                    variant: ButtonVariant::Primary,
                    message: LabMessage::RestartToUpdate,
                })
                .with_dismiss_label(self.text("app.update.later")),
            ),
            UpdateState::Restarting(offer) => Some(
                Toast::notice(
                    ToastTone::Success,
                    self.text("app.update.readyTitle"),
                    Some(self.format("app.update.readyDetail", &version(offer))),
                )
                .with_dismiss_label(self.text("app.update.later")),
            ),
            UpdateState::DownloadFailed(_) => Some(
                Toast::notice(
                    ToastTone::Warning,
                    self.text("app.update.failedTitle"),
                    Some(self.text("app.update.failedDetail")),
                )
                .with_action(ToastAction {
                    name: "retry",
                    label: self.text("app.update.retry"),
                    variant: ButtonVariant::Secondary,
                    message: LabMessage::InstallUpdate,
                })
                .with_dismiss_label(self.text("app.update.dismiss")),
            ),
            UpdateState::Idle | UpdateState::Current | UpdateState::CheckFailed => None,
        }
    }

    fn checked_label_due(&self) -> Option<Instant> {
        if !self.app_about_open || !matches!(self.updates.state(), UpdateState::Current) {
            return None;
        }

        let checked_at = self.updates.checked_at()?;
        let minutes = checked_at.elapsed().as_secs() / Self::SECONDS_PER_MINUTE;

        Some(checked_at + Duration::from_secs((minutes + 1) * Self::SECONDS_PER_MINUTE))
    }

    fn notice_catalog(&mut self) {
        let offline = self.catalog.offline();

        if offline {
            if !self.offline_notice.is_some_and(|notice| self.toasts.contains(notice)) {
                self.offline_notice = Some(self.toasts.show(
                    ToastTone::Warning,
                    self.text("app.offline.title"),
                    Some(self.text("app.offline.detail")),
                    true,
                ));
            }
        } else if let Some(notice) = self.offline_notice.take() {
            self.toasts.dismiss(notice);
            self.reconnected();
        }

        if self.catalog.failed() && !offline {
            if !self.catalog_notice.is_some_and(|notice| self.toasts.contains(notice)) {
                self.catalog_notice = Some(self.toasts.show(
                    ToastTone::Warning,
                    self.text("app.catalogUnavailable.title"),
                    Some(self.text("app.catalogUnavailable.detail")),
                    true,
                ));
            }
        } else if let Some(notice) = self.catalog_notice.take() {
            self.toasts.dismiss(notice);
        }
    }

    fn reconnected(&mut self) {
        if self.palette_listing.unavailable() {
            self.palette_listing.restart(&mut self.catalog);
        }

        if self.element_listing.unavailable() {
            self.element_listing.restart(&mut self.catalog);
        }

        if self.reactions.failure().is_some() {
            self.reactions.match_bench(&mut self.catalog, &Self::catalog_ids_of(&self.workspace.substance_ids()), true);
        }
    }

    fn settle(&mut self) {
        for item in self.workspace.entries() {
            self.catalog.ensure_detail(&item.substance.id);
        }

        self.reactions.match_bench(&mut self.catalog, &Self::catalog_ids_of(&self.workspace.substance_ids()), false);

        if self.table_open
            && let Some(symbol) = self.table_element.clone()
        {
            self.element_listing.show(&mut self.catalog, String::new(), Some(symbol));
        }

        if let Some(substance_id) = self.about_substance_id.clone().filter(|_| self.about_open) {
            self.catalog.ensure_detail(&substance_id);
        }

        self.drain_catalog();
        self.settle_stock();
        self.settle_adding();
        self.settle_run();
        self.settle_builder();
        self.settle_conditions();
        self.announce_bench();
        self.announce_reactions();
        self.refresh_palette_active();
        self.revision += 1;
    }

    fn settle_builder(&mut self) {
        let lineage = self.builder.editor.lineage();
        let sketch = self.builder.editor.sketch().clone();

        self.builder.analysis.follow(&sketch, lineage, &mut self.engine);
        self.builder.catalog.follow(self.builder.match_query(), Instant::now());
        self.builder.catalog.settle(&self.catalog);

        if !self.builder.open || self.builder_busy() {
            return;
        }

        let Some(status) = self.builder_status() else {
            return;
        };
        let mut parts = vec![crate::builder_hud_view::BuilderHudView::status_text(self, &status)];

        if let Some(found) = &self.builder.catalog.found {
            parts.push(self.format("lab.builder.catalogMatch", &[("name", found.name.clone().into())]));
        }

        let message = parts.join(". ");

        if message != self.announced_builder {
            self.announced_builder = message.clone();
            self.announcement = message;
        }
    }

    fn open_builder(&mut self) {
        self.run.stop();
        self.reactions_open = false;
        self.table_open = false;
        self.about_open = false;
        self.app_about_open = false;
        self.close_conditions();
        self.palette_open = false;
        self.builder.open = true;
    }

    fn builder_escape(&mut self) {
        let editor = &mut self.builder.editor;

        if editor.connecting() {
            editor.stop_connecting();
        } else if editor.selection().is_some() {
            editor.clear_selection();
        } else {
            self.builder.open = false;
        }
    }

    fn report_saved(&mut self, molecule_name: String, stored: bool) {
        let (tone, key) = if stored {
            (ToastTone::Success, "lab.builder.saved")
        } else {
            (ToastTone::Warning, "lab.builder.notStored")
        };
        let text = self.format(key, &[("name", molecule_name.into())]);

        self.toasts.show(tone, text, None, false);
    }

    fn settle_conditions(&mut self) {
        let now = Instant::now();
        let scored = self.scored_reactions();
        let focused = if self.conditions_open { self.analysis.focused_reaction(&scored).cloned() } else { None };

        self.analysis.request_verdicts(&scored, self.conditions, now);
        self.prediction.follow(self.reactions_open, self.workspace.entries(), &mut self.engine);
        self.analysis.request_focus(focused.as_ref(), &self.workspace.counts(), self.conditions, now);
    }

    fn refresh_palette_active(&mut self) {
        let identities: Vec<String> = self.palette_options().iter().map(|option| option.choice.identity()).collect();

        if identities != self.palette_identities {
            self.palette_active = (!identities.is_empty()).then_some(0);
            self.palette_identities = identities;
        }
    }

    fn announce_bench(&mut self) {
        let bench = self.workspace.entries().to_vec();
        let change = BenchChange::between(&self.previous_bench, &bench);

        if bench != self.previous_bench {
            self.run.bench_changed(&bench);
        }

        self.previous_bench = bench;

        let Some(change) = change else {
            return;
        };

        self.announcement = match change {
            BenchChange::Added { name, count } => {
                self.format("lab.announce.added", &[("name", name.into()), ("count", count.into())])
            }
            BenchChange::Removed { name, count } => {
                self.format("lab.announce.removed", &[("name", name.into()), ("count", count.into())])
            }
            BenchChange::Cleared => self.text("lab.announce.cleared"),
            BenchChange::Changed { size } => self.format("lab.announce.changed", &[("size", size.into())]),
        };
    }

    fn announce_reactions(&mut self) {
        if self.reactions.is_loading()
            || self.workspace.is_empty()
            || !self.analysis.settled(&self.scored_reactions(), self.conditions)
        {
            return;
        }

        let message = self.format(
            "lab.announce.reactions",
            &[("count", self.scored_reactions().len().into()), ("ready", self.ready_count().into())],
        );

        if message != self.announced_reactions {
            self.announced_reactions = message.clone();
            self.announcement = message;
        }
    }
}
