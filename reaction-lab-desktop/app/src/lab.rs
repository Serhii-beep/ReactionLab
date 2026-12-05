use std::time::{Duration, Instant};

use winit::event_loop::EventLoopProxy;

use crate::answer_failure::AnswerFailure;
use crate::answer_topic::AnswerTopic;
use crate::app_event::AppEvent;
use crate::bench_change::BenchChange;
use crate::bench_units::BenchUnits;
use crate::catalog::Catalog;
use crate::catalog_event::CatalogEvent;
use crate::catalog_reply::CatalogReply;
use crate::cursor_page::CursorPage;
use crate::element_summary::ElementSummary;
use crate::grid_step::GridStep;
use crate::hovered_unit::HoveredUnit;
use crate::lab_message::LabMessage;
use crate::lab_settings::LabSettings;
use crate::language::Language;
use crate::listing_kind::ListingKind;
use crate::message_argument::MessageArgument;
use crate::messages::Messages;
use crate::missing_reactant::MissingReactant;
use crate::palette_choice::PaletteChoice;
use crate::palette_option::PaletteOption;
use crate::periodic_cell::PeriodicCell;
use crate::reaction_matches::ReactionMatches;
use crate::reaction_summary::ReactionSummary;
use crate::scene_request::SceneRequest;
use crate::scored_reaction::ScoredReaction;
use crate::search_key::SearchKey;
use crate::substance_listing::SubstanceListing;
use crate::substance_summary::SubstanceSummary;
use crate::theme_choice::ThemeChoice;
use crate::toast_tone::ToastTone;
use crate::toasts::Toasts;
use crate::workspace::Workspace;
use crate::workspace_item::WorkspaceItem;

pub(crate) struct Lab {
    pub(crate) messages: Messages,
    pub(crate) catalog: Catalog,
    pub(crate) workspace: Workspace,
    pub(crate) palette_listing: SubstanceListing,
    pub(crate) element_listing: SubstanceListing,
    pub(crate) reactions: ReactionMatches,
    pub(crate) toasts: Toasts,
    pub(crate) palette_open: bool,
    pub(crate) palette_query: String,
    pub(crate) palette_active: Option<usize>,
    pub(crate) reactions_open: bool,
    pub(crate) table_open: bool,
    pub(crate) table_element: Option<String>,
    pub(crate) about_open: bool,
    pub(crate) about_substance_id: Option<String>,
    pub(crate) language_menu_open: bool,
    pub(crate) theme_menu_open: bool,
    pub(crate) theme_choice: ThemeChoice,
    pub(crate) hovered: Option<HoveredUnit>,
    pub(crate) clicked_unit_id: Option<String>,
    pub(crate) stocking_reaction_id: Option<String>,
    pub(crate) announcement: String,
    requested_selection: Option<String>,
    palette_search_due: Option<Instant>,
    palette_identities: Vec<String>,
    stock_pending: Vec<MissingReactant>,
    previous_bench: Vec<WorkspaceItem>,
    announced_reactions: String,
    catalog_notice: Option<u64>,
    scene_requests: Vec<SceneRequest>,
    settings: LabSettings,
    revision: u64,
}

impl Lab {
    const PALETTE_DEBOUNCE_MILLISECONDS: u64 = 300;
    const SUBSTANCE_LIMIT: usize = 8;
    const ELEMENT_LIMIT: usize = 3;
    const REACTION_LIMIT: usize = 3;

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
            toasts: Toasts::new(),
            palette_open: false,
            palette_query: String::new(),
            palette_active: None,
            reactions_open: false,
            table_open: false,
            table_element: None,
            about_open: false,
            about_substance_id: None,
            language_menu_open: false,
            theme_menu_open: false,
            theme_choice: settings.theme(),
            hovered: None,
            clicked_unit_id: None,
            stocking_reaction_id: None,
            announcement: String::new(),
            requested_selection: None,
            palette_search_due: None,
            palette_identities: Vec::new(),
            stock_pending: Vec::new(),
            previous_bench: Vec::new(),
            announced_reactions: String::new(),
            catalog_notice: None,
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
        self.scored_reactions().iter().filter(|scored| scored.readiness.runnable).count()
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
        let substances = self.text("lab.palette.substances");
        let elements = self.text("lab.palette.elements");
        let reactions = self.text("lab.palette.reactions");
        let mut options: Vec<PaletteOption> = self
            .palette_listing
            .items()
            .iter()
            .take(Self::SUBSTANCE_LIMIT)
            .map(|substance| PaletteOption {
                label: format!("{} {}", substance.formula, substance.name),
                group: substances.clone(),
                choice: PaletteChoice::Substance(substance.clone()),
            })
            .collect();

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
        [self.palette_search_due, self.catalog.next_deadline(), self.toasts.next_deadline()].into_iter().flatten().min()
    }

    pub(crate) fn tick(&mut self, now: Instant) -> bool {
        let mut changed = false;

        if self.palette_search_due.is_some_and(|due| due <= now) {
            self.palette_search_due = None;
            self.search_palette();
            changed = true;
        }

        self.catalog.tick(now);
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
                    self.reactions.match_bench(&mut self.catalog, &self.workspace.substance_ids(), true);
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
            LabMessage::DismissToast(id) => self.toasts.dismiss(id),
            LabMessage::Dismiss => self.dismiss(),
            LabMessage::RemoveSelected => {
                if let Some(substance_id) = self.selected_id().map(str::to_string) {
                    self.workspace.remove_one(&substance_id);
                }
            }
        }

        self.drain_catalog();
        self.settle();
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
        }
    }

    fn open_table(&mut self, symbol: Option<String>) {
        if symbol.is_some() {
            self.table_element = symbol;
        }

        self.reactions_open = false;
        self.about_open = false;
        self.table_open = true;
    }

    fn open_reactions(&mut self) {
        self.table_open = false;
        self.about_open = false;
        self.reactions_open = true;
    }

    fn open_about(&mut self, substance_id: String) {
        self.about_substance_id = Some(substance_id);
        self.reactions_open = false;
        self.table_open = false;
        self.about_open = true;
    }

    fn dismiss(&mut self) {
        self.requested_selection = None;
        self.reactions_open = false;
        self.table_open = false;
        self.about_open = false;
        self.language_menu_open = false;
        self.theme_menu_open = false;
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
        self.reactions.match_bench(&mut self.catalog, &self.workspace.substance_ids(), true);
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
                    CatalogEvent::AvailabilityChanged => self.notice_catalog(),
                    CatalogEvent::ElementsChanged | CatalogEvent::DetailsChanged => {}
                    CatalogEvent::Answered { topic, body } => self.answered(topic, Ok(body)),
                    CatalogEvent::Unanswered { topic, failure } => self.answered(topic, Err(failure)),
                }
            }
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
        }
    }

    fn notice_catalog(&mut self) {
        if self.catalog.failed() {
            if self.catalog_notice.is_none() {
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

    fn settle(&mut self) {
        for item in self.workspace.entries() {
            self.catalog.ensure_detail(&item.substance.id);
        }

        self.reactions.match_bench(&mut self.catalog, &self.workspace.substance_ids(), false);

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
        self.announce_bench();
        self.announce_reactions();
        self.refresh_palette_active();
        self.revision += 1;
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
        if self.reactions.is_loading() || self.workspace.is_empty() {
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
