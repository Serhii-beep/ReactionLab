use std::collections::HashMap;
use std::error::Error;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};

use accesskit_winit::Adapter;
use reaction_lab_render::glam::DVec2;
use reaction_lab_render::{
    BenchArea, BenchCamera, BenchClick, BenchRenderer, BenchScene, ClickTracker, FixedStep, FrameOutcome, GpuContext,
    Look, MouseButton, QualityGovernor, SceneSurface, ThemeColors, wgpu,
};
use reaction_lab_ui::{DesignTokens, Ui, UiBackdrop, UiRect, UiSettings};
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, KeyEvent, MouseScrollDelta, Touch, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{CursorIcon, Theme, Window};

use crate::app_event::AppEvent;
use crate::app_icon::AppIcon;
use crate::bench_bar_view::BenchBarView;
use crate::bench_units::BenchUnits;
use crate::builder_hud_view::BuilderHudView;
use crate::builder_overlay::BuilderOverlay;
use crate::builder_target::BuilderTarget;
use crate::charge_badge::ChargeBadge;
use crate::chem_formula_view::ChemFormulaView;
use crate::command_bar_view::CommandBarView;
use crate::conditions_sheet_view::ConditionsSheetView;
use crate::energy_diagram_view::EnergyDiagramView;
use crate::frame_clock::FrameClock;
use crate::frame_stats::FrameStats;
use crate::hovered_unit::HoveredUnit;
use crate::hud_placement::HudPlacement;
use crate::lab::Lab;
use crate::lab_frame::LabFrame;
use crate::lab_message::LabMessage;
use crate::lab_view::LabView;
use crate::object_hud_view::ObjectHudView;
use crate::palette_view::PaletteView;
use crate::ring_placement::RingPlacement;
use crate::run_command::RunCommand;
use crate::scene_request::SceneRequest;
use crate::shell_colors::ShellColors;
use crate::shell_style::ShellStyle;
use crate::sketch_units::SketchUnits;
use crate::system_clipboard::SystemClipboard;
use crate::system_settings::SystemSettings;
use crate::ui_overlay::UiOverlay;

pub struct LabWindow {
    window: Arc<Window>,
    gpu: GpuContext,
    scene_surface: SceneSurface,
    bench_renderer: BenchRenderer,
    bench_camera: BenchCamera,
    bench_scene: BenchScene,
    bench_units: BenchUnits,
    access: Adapter,
    ui: Ui<LabMessage>,
    lab: Lab,
    clicks: ClickTracker,
    opened_at: Instant,
    frame_clock: FrameClock,
    fixed_step: FixedStep,
    quality_governor: QualityGovernor,
    frame_stats: Option<FrameStats>,
    refresh_interval: Option<Duration>,
    settings: SystemSettings,
    look: Look,
    system_dark: bool,
    dark: bool,
    modifiers: ModifiersState,
    cursor: Option<DVec2>,
    cursor_icon: CursorIcon,
    ime_allowed: bool,
    units_signature: u64,
    sketch_signature: u64,
    bench_covered: Option<f64>,
    unit_substances: Vec<(String, String)>,
    highlight: HashMap<String, f64>,
    shown_revision: u64,
    shown_frame: Option<LabFrame>,
    shown_style: Option<ShellStyle>,
    access_dirty: bool,
    needs_present: bool,
    presented_last_frame: bool,
}

impl LabWindow {
    const PIXELS_PER_WHEEL_NOTCH: f64 = 100.0;
    const DEFAULT_WHEEL_LINES: f64 = 3.0;
    const SLOWEST_REFRESH_MILLIHERTZ: u32 = 10_000;
    const LARGEST_PIXEL_RATIO: f64 = 2.0;
    const HOVER_LEVEL: f64 = 0.6;
    const SELECTED_LEVEL: f64 = 1.0;
    const HUD_GAP: f32 = 12.0;
    const HUD_EDGE: f32 = 12.0;
    const CAPTION_GAP: f32 = 8.0;
    const TITLE: &str = "ReactionLab";

    pub fn open(event_loop: &ActiveEventLoop, proxy: &EventLoopProxy<AppEvent>) -> Result<Self, Box<dyn Error>> {
        let attributes = AppIcon::decorate(
            Window::default_attributes()
                .with_title(Self::TITLE)
                .with_inner_size(LogicalSize::new(1280.0, 800.0))
                .with_visible(false),
        );
        let window = Arc::new(event_loop.create_window(attributes)?);
        let access = Adapter::with_event_loop_proxy(event_loop, &window, proxy.clone());
        let display = Box::new(event_loop.owned_display_handle());
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(display));
        let surface = instance.create_surface(Arc::clone(&window))?;
        let gpu = pollster::block_on(GpuContext::new(instance, Some(&surface)))?;
        let size = window.inner_size();
        let scene_surface = SceneSurface::new(surface, &gpu, size.width, size.height)?;
        let quality_governor = QualityGovernor::default();
        let frame_stats = FrameStats::from_arguments();
        let level = quality_governor.level();
        let scale = window.scale_factor();
        let area = Self::bench_area(scene_surface.size(), scale);
        let resolution_scale = Self::resolution_scale(&window, level.resolution_scale);
        let mut bench_renderer = BenchRenderer::new(&gpu, area, resolution_scale, level.tier, scene_surface.format());
        let (viewport_width, viewport_height) = Self::bench_viewport(area, scale);
        let bench_camera = BenchCamera::new(viewport_width, viewport_height);
        let settings = SystemSettings::read();
        let mut ui = Ui::new(gpu.device(), scene_surface.format());

        if frame_stats.is_some() {
            bench_renderer.time_gpu(&gpu);
        }

        if let Some(clipboard) = SystemClipboard::open() {
            ui.set_clipboard(Box::new(clipboard));
        }

        let lab = Lab::new(proxy);
        let system_dark = Self::system_dark(&window);
        let dark = lab.dark(system_dark);
        let refresh_interval = Self::monitor_refresh_interval(&window);
        let mut lab_window = Self {
            window,
            gpu,
            scene_surface,
            bench_renderer,
            bench_camera,
            bench_scene: BenchScene::default(),
            bench_units: BenchUnits::new(),
            access,
            ui,
            lab,
            clicks: ClickTracker::default(),
            opened_at: Instant::now(),
            frame_clock: FrameClock::default(),
            fixed_step: FixedStep::default(),
            quality_governor,
            frame_stats,
            refresh_interval,
            settings,
            look: Self::look_for(dark),
            system_dark,
            dark,
            modifiers: ModifiersState::empty(),
            cursor: None,
            cursor_icon: CursorIcon::Default,
            ime_allowed: false,
            units_signature: 0,
            sketch_signature: 0,
            bench_covered: None,
            unit_substances: Vec::new(),
            highlight: HashMap::new(),
            shown_revision: u64::MAX,
            shown_frame: None,
            shown_style: None,
            access_dirty: true,
            needs_present: true,
            presented_last_frame: false,
        };

        lab_window.apply_settings();
        lab_window.fit_ui_to_surface();
        lab_window.bench_scene.set_effects_quality(&level);
        lab_window.draw()?;
        lab_window.show_maximized();

        Ok(lab_window)
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.lab.next_deadline()
    }

    pub fn quit_requested(&self) -> bool {
        self.lab.updates.applying()
    }

    pub fn tick(&mut self, now: Instant) {
        if self.lab.tick(now) {
            self.after_lab_change();
        }
    }

    pub fn user_event(&mut self, event: AppEvent) {
        match event {
            AppEvent::Catalog(reply) => {
                self.lab.receive(reply);
                self.after_lab_change();
            }
            AppEvent::Engine(reply) => {
                self.lab.receive_engine(reply);
                self.after_lab_change();
            }
            AppEvent::Update(reply) => {
                self.lab.receive_update(reply);
                self.after_lab_change();
            }
            AppEvent::Access(event) => match event.window_event {
                accesskit_winit::WindowEvent::InitialTreeRequested => {
                    self.access_dirty = true;
                    self.publish_access();
                }
                accesskit_winit::WindowEvent::ActionRequested(request) => {
                    let response = self.ui.handle_action(&request);

                    self.access_dirty = true;
                    self.apply(response.messages);
                    self.request_frame();
                }
                accesskit_winit::WindowEvent::AccessibilityDeactivated => {}
            },
        }
    }

    pub fn window_event(&mut self, event: &WindowEvent) {
        self.access.process_event(&self.window, event);

        match event {
            WindowEvent::Resized(size) => self.resize(*size),
            WindowEvent::ScaleFactorChanged { .. } => self.change_scale_factor(),
            WindowEvent::Moved(_) => self.refresh_interval = Self::monitor_refresh_interval(&self.window),
            WindowEvent::ThemeChanged(theme) => {
                self.system_dark = *theme == Theme::Dark;
                self.apply_theme();
            }
            WindowEvent::Occluded(false) => self.request_frame(),
            WindowEvent::Focused(focused) => self.change_focus(*focused, event),
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
                self.deliver_to_ui(event);
            }
            WindowEvent::CursorMoved { position, .. } => self.move_cursor(*position, event),
            WindowEvent::CursorLeft { .. } => self.leave(event),
            WindowEvent::MouseInput { state, button, .. } => self.change_button(*state, *button, event),
            WindowEvent::MouseWheel { delta, .. } => self.scroll(*delta, event),
            WindowEvent::KeyboardInput { event: key_event, .. } => self.press_key(key_event, event),
            WindowEvent::Ime(_) => {
                self.deliver_to_ui(event);
            }
            WindowEvent::Touch(touch) => self.touch(*touch),
            _ => {}
        }
    }

    pub fn draw(&mut self) -> Result<(), Box<dyn Error>> {
        let size = self.window.inner_size();

        if size.width == 0 || size.height == 0 {
            return Ok(());
        }

        let now = Instant::now();
        let delta_seconds = self.frame_clock.tick(now, self.refresh_interval);

        for _ in 0..self.fixed_step.advance(delta_seconds) {
            self.bench_scene.step(FixedStep::SECONDS);
        }

        let finished = self.bench_scene.director_mut().take_finished();
        let elapsed_seconds = self.bench_scene.director().elapsed_seconds();

        if self.lab.observe_run(elapsed_seconds, finished) {
            self.after_lab_change();
        }

        self.follow_bench_coverage();

        let update =
            self.bench_scene.update(delta_seconds, self.fixed_step.remainder_seconds(), &mut self.bench_camera);
        let glow_arrived = self.bench_renderer.run_effects(&self.gpu, &mut self.bench_scene);
        let view_changed = self.refresh_view();
        let ui_animating = self.ui.update(now);
        let settling =
            self.shown_frame.as_ref().is_some_and(|shown| *shown != self.lab_frame()) || self.view_outdated();

        self.publish_access();
        self.follow_text_input();

        let mut presented = false;

        if update.present || glow_arrived || self.needs_present || view_changed || ui_animating {
            self.needs_present = false;
            presented = self.present(size)?;
        }

        if presented {
            self.govern(delta_seconds, now);
        }

        self.presented_last_frame = presented && (update.present || update.animating);

        if update.present
            || update.animating
            || glow_arrived
            || self.bench_renderer.awaiting_effects()
            || ui_animating
            || settling
        {
            self.window.request_redraw();
        } else {
            self.frame_clock.rest();
        }

        Ok(())
    }

    fn view_outdated(&self) -> bool {
        self.lab.revision() != self.shown_revision
    }

    fn refresh_view(&mut self) -> bool {
        let frame = self.lab_frame();
        let style = self.style();

        if self.shown_frame.as_ref() == Some(&frame) && Some(style) == self.shown_style && !self.view_outdated() {
            return false;
        }

        self.ui.set_root(LabView::build(&style, &self.lab, &frame));
        self.shown_frame = Some(frame);
        self.shown_style = Some(style);
        self.shown_revision = self.lab.revision();
        self.access_dirty = true;

        true
    }

    fn style(&self) -> ShellStyle {
        ShellStyle::new(self.dark, self.logical_size().0)
    }

    fn lab_frame(&self) -> LabFrame {
        let (width, height) = self.logical_size();

        LabFrame {
            width,
            height,
            hud: self.hud_placement(),
            language_rect: self.ui.rect_of(CommandBarView::language_key()),
            theme_rect: self.ui.rect_of(CommandBarView::theme_key()),
            reaction_select_rect: self.ui.rect_of(ConditionsSheetView::select_key()),
            energy_plot_rect: self.ui.rect_of(EnergyDiagramView::plot_key()),
            builder_overlay: self.builder_overlay(),
        }
    }

    fn hud_placement(&self) -> Option<HudPlacement> {
        let unit_id = self.lab.hud_unit_id()?;
        let anchor = self.bench_scene.anchor_for(&unit_id, &self.bench_camera)?;
        let visible = anchor.on_screen && self.lab.hud_substance().is_some();
        let center_left = anchor.center_x as f32;
        let center_top = anchor.center_y as f32;
        let radius = anchor.radius_pixels as f32;
        let viewport_width = anchor.viewport_width as f32;
        let viewport_height = anchor.viewport_height as f32;
        let clamp_left = |left: f32, width: f32| left.max(Self::HUD_EDGE).min(viewport_width - width - Self::HUD_EDGE);
        let mut caption_top = center_top + radius + Self::HUD_GAP;
        let toolbar = self.lab.selected_id().map(|_| {
            let above = center_top - radius - Self::HUD_GAP - ObjectHudView::TOOLBAR_HEIGHT;
            let flipped = above < Self::HUD_EDGE;
            let top = if flipped { center_top + radius + Self::HUD_GAP } else { above };

            if flipped {
                caption_top = top + ObjectHudView::TOOLBAR_HEIGHT + Self::CAPTION_GAP;
            }

            (
                clamp_left(center_left - ObjectHudView::TOOLBAR_WIDTH / 2.0, ObjectHudView::TOOLBAR_WIDTH).round(),
                top.round(),
            )
        });
        let (caption_width, caption_height) =
            self.ui.rect_of(ObjectHudView::caption_key()).map_or((0.0, 0.0), |rect| (rect.width, rect.height));
        let top = caption_top.min(viewport_height - Self::HUD_EDGE - caption_height);

        Some(HudPlacement {
            toolbar,
            caption: (clamp_left(center_left - caption_width / 2.0, caption_width).round(), top.round()),
            visible,
        })
    }

    fn present(&mut self, size: PhysicalSize<u32>) -> Result<bool, Box<dyn Error>> {
        let area = self.bench_renderer.area();
        let colors = ShellColors::of(self.dark);
        let backdrop = UiBackdrop {
            placement: UiRect::new(0.0, area.top as f32, area.width() as f32, area.height() as f32),
            bench_background: colors.surface_void,
        };

        self.ui.prepare(
            self.gpu.device(),
            self.gpu.queue(),
            self.scene_surface.size(),
            Some(backdrop),
            colors.surface_void,
        );

        let mut overlay = UiOverlay { ui: &mut self.ui, device: self.gpu.device(), window: &self.window };
        let outcome = self.bench_renderer.draw(
            &self.gpu,
            &self.scene_surface,
            &self.look,
            &self.bench_camera,
            &self.bench_scene,
            &mut overlay,
        );
        let presented = matches!(outcome, FrameOutcome::Presented);

        match outcome {
            FrameOutcome::Presented => {}
            FrameOutcome::Skipped => self.needs_present = true,
            FrameOutcome::Reconfigured => self.request_frame(),
            FrameOutcome::SurfaceLost => {
                let surface = self.gpu.create_surface(Arc::clone(&self.window))?;

                self.scene_surface = SceneSurface::new(surface, &self.gpu, size.width, size.height)?;
                self.fit_renderer_to_surface();
                self.request_frame();
            }
        }

        Ok(presented)
    }

    fn govern(&mut self, delta_seconds: f64, now: Instant) {
        if self.presented_last_frame
            && let Some(level) = self.quality_governor.sample(delta_seconds)
        {
            self.bench_scene.set_detail_ceiling(level.detail_ceiling, &self.bench_camera);
            self.bench_scene.set_effects_quality(&level);
            self.fit_renderer_to_surface();
            self.request_frame();
        }

        if let Some(frame_stats) = &mut self.frame_stats {
            frame_stats.count(
                now,
                self.quality_governor.last_interval_seconds(),
                self.bench_renderer.gpu_milliseconds(),
                self.quality_governor.level().name,
            );
        }
    }

    fn deliver_to_ui(&mut self, event: &WindowEvent) -> bool {
        let response = self.ui.handle_event(event, Instant::now());

        if response.redraw {
            self.access_dirty = true;
            self.request_frame();
        }

        self.apply(response.messages);

        response.consumed
    }

    fn apply(&mut self, messages: Vec<LabMessage>) {
        if messages.is_empty() {
            return;
        }

        for message in messages {
            let steps_palette =
                matches!(message, LabMessage::PaletteStep(_) | LabMessage::PaletteFirst | LabMessage::PaletteLast);

            self.lab.update(message);

            if steps_palette && let Some(index) = self.lab.palette_active {
                self.ui.scroll_into_view(PaletteView::option_key(index));
            }
        }

        self.after_lab_change();
    }

    fn after_lab_change(&mut self) {
        self.sync_scene();
        self.apply_theme();
        self.request_frame();
    }

    fn sync_scene(&mut self) {
        let animated = !self.settings.reduced_motion;

        for command in self.lab.run.take_commands() {
            match command {
                RunCommand::Start(script) => self.bench_scene.begin_run(script, &mut self.bench_camera, animated),
                RunCommand::Pause => self.bench_scene.director_mut().pause(),
                RunCommand::Resume => self.bench_scene.director_mut().resume(),
                RunCommand::Seek(seconds) => self.bench_scene.director_mut().seek(seconds),
                RunCommand::Stop => self.bench_scene.end_run(),
            }
        }

        if self.lab.builder_active() {
            self.sync_sketch(animated);
        } else {
            self.sketch_signature = 0;
            self.bench_scene.set_symmetry_guides(None);
        }

        let signature = self.units_signature();

        if self.lab.run_active() || self.lab.builder_active() {
            self.units_signature = 0;
        } else if signature != self.units_signature {
            self.units_signature = signature;

            let units = self.bench_units.build(
                self.lab.workspace.entries(),
                self.lab.catalog.details(),
                self.lab.catalog.elements(),
                &HashMap::new(),
            );

            self.unit_substances = units.iter().map(|unit| (unit.id.clone(), unit.substance_id.clone())).collect();
            self.bench_scene.cover_bench(0.0, animated, &mut self.bench_camera);
            self.bench_scene.set_units(&units, &mut self.bench_camera, animated);

            let hovered = self.cursor.filter(|cursor| self.over_bench(*cursor)).and_then(|cursor| self.pick(cursor));

            self.lab.hover(hovered);
        }

        self.bench_scene.set_ambient(self.lab.bench_ambient());

        let levels = self.highlight_levels();

        if levels != self.highlight {
            self.bench_scene.set_highlight(levels.clone());
            self.highlight = levels;
        }

        for request in self.lab.take_scene_requests() {
            match request {
                SceneRequest::Fit => self.bench_scene.frame(&mut self.bench_camera, animated),
                SceneRequest::FocusUnit(unit_id) => {
                    self.bench_scene.focus_unit(&unit_id, &mut self.bench_camera, animated);
                }
            }
        }
    }

    fn sync_sketch(&mut self, animated: bool) {
        let placed = self.lab.builder.analysis.placed.clone();
        let open_valence_color =
            if self.dark { ThemeColors::DARK.text_tertiary } else { ThemeColors::LIGHT.text_tertiary };
        let mut hasher = DefaultHasher::new();

        self.dark.hash(&mut hasher);

        if let Some(placed) = &placed {
            placed.sketch.hash(&mut hasher);

            for position in placed.positions.iter().chain(&placed.open_valence_positions) {
                position.to_array().map(f64::to_bits).hash(&mut hasher);
            }
        }

        let signature = hasher.finish().max(1);

        if signature != self.sketch_signature {
            self.sketch_signature = signature;

            let units: Vec<_> = placed
                .as_ref()
                .and_then(|placed| SketchUnits::unit_of(placed, self.lab.catalog.elements(), open_valence_color))
                .into_iter()
                .collect();

            self.bench_scene.set_units(&units, &mut self.bench_camera, animated);
        }

        let guides = placed
            .as_ref()
            .filter(|_| self.lab.builder.show_symmetry && self.lab.builder.complete())
            .and_then(|placed| {
                let first = self.bench_scene.atom_position(SketchUnits::UNIT_ID, 0)?;

                SketchUnits::guides_of(placed, first)
            });

        self.bench_scene.set_symmetry_guides(guides);
    }

    fn builder_target_at(&self, cursor: DVec2) -> Option<BuilderTarget> {
        const BOND_REACH: f64 = 0.18;

        let placed = self.lab.builder.analysis.placed.as_ref()?;
        let point = self.bench_point(cursor);

        if let Some(pick) = self.bench_scene.pick_atom(&self.bench_camera, point) {
            return SketchUnits::atom_target(placed, &pick);
        }

        self.bench_scene
            .pick_bond(&self.bench_camera, point, BOND_REACH)
            .and_then(|pick| SketchUnits::bond_target(placed, &pick))
    }

    fn builder_overlay(&self) -> Option<BuilderOverlay> {
        const BOND_ANCHOR_RADIUS: f64 = 0.22;
        const RING_GAP: f64 = 4.0;

        if !self.lab.builder_active() {
            return None;
        }

        let placed = self.lab.builder.analysis.placed.as_ref()?;
        let editor = &self.lab.builder.editor;
        let sketch = editor.sketch();
        let ring_of = |target: BuilderTarget| {
            let anchor = match target {
                BuilderTarget::Bond(from_key, to_key) => self.bench_scene.bond_anchor(
                    SketchUnits::UNIT_ID,
                    (placed.sketch.index_of_key(from_key)?, placed.sketch.index_of_key(to_key)?),
                    BOND_ANCHOR_RADIUS,
                    &self.bench_camera,
                ),
                _ => self.bench_scene.atom_anchor(
                    SketchUnits::UNIT_ID,
                    SketchUnits::atom_index_of(placed, target)?,
                    &self.bench_camera,
                ),
            }
            .filter(|anchor| anchor.on_screen && anchor.viewport_height > 0.0)?;
            let diameter = (2.0 * (anchor.radius_pixels + RING_GAP)).round();

            Some(RingPlacement {
                left: (anchor.center_x - diameter / 2.0).round() as f32,
                top: (anchor.center_y - diameter / 2.0).round() as f32,
                diameter: diameter as f32,
            })
        };
        let keyed = |selection: Option<crate::sketch_selection::SketchSelection>| {
            crate::keyed_selection::KeyedSelection::of(selection, sketch).map(|keyed| match keyed {
                crate::keyed_selection::KeyedSelection::Atom(key) => BuilderTarget::Atom(key),
                crate::keyed_selection::KeyedSelection::Bond(from, to) => BuilderTarget::Bond(from, to),
            })
        };
        let charges = placed
            .description
            .atoms
            .iter()
            .enumerate()
            .filter_map(|(index, atom)| {
                let text = ChemFormulaView::charge_text(atom.formal_charge)?;
                let anchor = self
                    .bench_scene
                    .atom_anchor(SketchUnits::UNIT_ID, index, &self.bench_camera)
                    .filter(|anchor| anchor.on_screen)?;

                Some(ChargeBadge {
                    text,
                    inferred: atom.formal_charge_inferred,
                    left: (anchor.center_x + anchor.radius_pixels * 0.7).round() as f32,
                    top: (anchor.center_y - anchor.radius_pixels * 1.3).round() as f32,
                })
            })
            .collect();

        Some(BuilderOverlay {
            selection: keyed(editor.selection()).and_then(ring_of),
            anchor: editor
                .connecting_from()
                .and_then(|atom| keyed(Some(crate::sketch_selection::SketchSelection::Atom(atom))))
                .and_then(ring_of),
            hover: self.lab.builder_hovered.and_then(ring_of),
            charges,
        })
    }

    fn units_signature(&self) -> u64 {
        let mut hasher = DefaultHasher::new();

        for item in self.lab.workspace.entries() {
            item.substance.id.hash(&mut hasher);
            item.count.hash(&mut hasher);
            self.lab.catalog.detail(&item.substance.id).is_some().hash(&mut hasher);
        }

        self.lab.catalog.elements().len().hash(&mut hasher);
        self.lab.run_active().hash(&mut hasher);

        hasher.finish()
    }

    fn highlight_levels(&self) -> HashMap<String, f64> {
        let selected = self.lab.selected_id();
        let mut levels: HashMap<String, f64> = self
            .unit_substances
            .iter()
            .filter(|(_, substance_id)| Some(substance_id.as_str()) == selected)
            .map(|(unit_id, _)| (unit_id.clone(), Self::SELECTED_LEVEL))
            .collect();

        if let Some(hovered) = &self.lab.hovered
            && !levels.contains_key(&hovered.unit_id)
        {
            levels.insert(hovered.unit_id.clone(), Self::HOVER_LEVEL);
        }

        levels
    }

    fn apply_theme(&mut self) {
        let dark = self.lab.dark(self.system_dark);

        if dark != self.dark {
            self.dark = dark;
            self.look = Self::look_for(dark);
            self.request_frame();
        }
    }

    fn follow_bench_coverage(&mut self) {
        let panel = if self.lab.builder_active() {
            BuilderHudView::panel_key()
        } else if self.lab.run_active() {
            BenchBarView::panel_key()
        } else {
            self.bench_covered = None;

            return;
        };
        let Some(bar) = self.ui.rect_of(panel) else {
            return;
        };
        let viewport_bottom = f64::from(self.logical_size().1);
        let covered = (viewport_bottom - f64::from(bar.top)).max(0.0);

        if self.bench_covered == Some(covered) {
            return;
        }

        let animated = !self.settings.reduced_motion;

        self.bench_covered = Some(covered);
        self.bench_scene.cover_bench(covered, animated, &mut self.bench_camera);

        if self.lab.builder_active() {
            self.bench_scene.frame(&mut self.bench_camera, animated);
        } else if !animated {
            self.bench_scene.frame(&mut self.bench_camera, false);
        }

        self.window.request_redraw();
    }

    fn apply_settings(&mut self) {
        self.lab.set_reduced_motion(self.settings.reduced_motion);
        self.ui.set_settings(UiSettings {
            reduced_motion: self.settings.reduced_motion,
            wheel_lines: self.settings.wheel_lines,
            double_click_seconds: self.settings.double_click_seconds as f32,
        });
        self.clicks.set_double_click_seconds(self.settings.double_click_seconds);
        self.bench_scene.set_reduced_motion(self.settings.reduced_motion);
    }

    fn change_focus(&mut self, focused: bool, event: &WindowEvent) {
        self.deliver_to_ui(event);

        if focused {
            self.settings = SystemSettings::read();
            self.apply_settings();
            self.refresh_system_theme();
            self.lab.window_focused();
            self.after_lab_change();
        } else {
            self.bench_camera.cancel();
            self.clicks = ClickTracker::default();
            self.clicks.set_double_click_seconds(self.settings.double_click_seconds);
        }
    }

    #[cfg(target_os = "linux")]
    fn refresh_system_theme(&mut self) {
        if self.window.theme().is_none()
            && let Some(dark) = crate::portal_theme::PortalTheme::prefers_dark()
        {
            self.system_dark = dark;
            self.apply_theme();
        }
    }

    #[cfg(not(target_os = "linux"))]
    fn refresh_system_theme(&mut self) {}

    fn move_cursor(&mut self, position: PhysicalPosition<f64>, event: &WindowEvent) {
        let cursor = self.logical(position);
        let bench_cursor = self.bench_point(cursor);

        self.cursor = Some(cursor);

        if self.bench_camera.is_dragging() || self.clicks.is_pressed() {
            self.bench_camera.move_cursor(bench_cursor);
            self.clicks.move_pointer(bench_cursor);
            self.window.request_redraw();
            self.update_cursor_icon();

            return;
        }

        let consumed = self.deliver_to_ui(event);

        self.bench_camera.move_cursor(bench_cursor);

        if self.lab.builder_active() {
            let target = if consumed || !self.over_bench(cursor) { None } else { self.builder_target_at(cursor) };

            if self.lab.builder_hover(target) {
                self.request_frame();
            }
        } else {
            let hovered = if consumed || !self.over_bench(cursor) { None } else { self.pick(cursor) };

            if self.lab.hover(hovered) {
                self.sync_scene();
                self.request_frame();
            }
        }

        self.update_cursor_icon();
    }

    fn leave(&mut self, event: &WindowEvent) {
        self.deliver_to_ui(event);

        if !self.bench_camera.is_dragging() {
            self.cursor = None;

            if self.lab.hover(None) {
                self.sync_scene();
                self.request_frame();
            }
        }
    }

    fn change_button(&mut self, state: ElementState, button: winit::event::MouseButton, event: &WindowEvent) {
        let Some(cursor) = self.cursor else {
            return;
        };
        let bench_cursor = self.bench_point(cursor);

        match state {
            ElementState::Pressed => {
                let consumed = self.deliver_to_ui(event);

                if consumed || !self.over_bench(cursor) {
                    return;
                }

                if let Some(camera_button) = Self::camera_button(button) {
                    self.bench_camera.press(camera_button, bench_cursor);

                    if camera_button == MouseButton::Left {
                        self.clicks.press(bench_cursor, self.opened_at.elapsed().as_secs_f64());
                    }
                }
            }
            ElementState::Released => {
                let bench_owned = self.clicks.is_pressed() || self.bench_camera.is_dragging();

                if !bench_owned {
                    self.deliver_to_ui(event);
                }

                if let Some(camera_button) = Self::camera_button(button) {
                    self.bench_camera.release(camera_button, bench_cursor);

                    if camera_button == MouseButton::Left
                        && let Some(click) = self.clicks.release()
                    {
                        self.click_bench(click, cursor);
                    }
                }
            }
        }

        self.window.request_redraw();
        self.update_cursor_icon();
    }

    fn click_bench(&mut self, click: BenchClick, cursor: DVec2) {
        if self.lab.builder_active() {
            match click {
                BenchClick::Single => {
                    let target = self.builder_target_at(cursor);

                    self.lab.builder_click(target, self.modifiers.shift_key());
                }
                BenchClick::Double => self.bench_scene.frame(&mut self.bench_camera, !self.settings.reduced_motion),
            }

            self.after_lab_change();

            return;
        }

        let picked = self.pick(cursor);

        match click {
            BenchClick::Single => self.lab.click_unit(picked),
            BenchClick::Double => self.lab.double_click_unit(picked),
        }

        self.after_lab_change();
    }

    fn scroll(&mut self, wheel_movement: MouseScrollDelta, event: &WindowEvent) {
        if self.deliver_to_ui(event) {
            return;
        }

        let Some(cursor) = self.cursor.filter(|cursor| self.over_bench(*cursor)) else {
            return;
        };
        let lines = f64::from(self.settings.wheel_lines) / Self::DEFAULT_WHEEL_LINES;
        let scroll_pixels = match wheel_movement {
            _ if self.modifiers.shift_key() => 0.0,
            MouseScrollDelta::LineDelta(_, notches) => -f64::from(notches) * Self::PIXELS_PER_WHEEL_NOTCH * lines,
            MouseScrollDelta::PixelDelta(pixels) => -pixels.to_logical::<f64>(self.window.scale_factor()).y,
        };

        self.bench_camera.scroll(scroll_pixels, self.modifiers.control_key(), self.bench_point(cursor));
        self.window.request_redraw();
    }

    fn press_key(&mut self, key_event: &KeyEvent, event: &WindowEvent) {
        if self.deliver_to_ui(event) || key_event.state != ElementState::Pressed {
            return;
        }

        let command = self.modifiers.control_key() || self.modifiers.super_key();
        let shift = self.modifiers.shift_key();
        let plain = !command && !shift && !self.modifiers.alt_key();
        let typing = self.ui.wants_text_input();
        let builder_message = (!typing && self.lab.builder_active())
            .then(|| self.builder_key(&key_event.logical_key, command, shift, plain))
            .flatten();
        let message = match &key_event.logical_key {
            Key::Character(character) if command && character.eq_ignore_ascii_case("k") => {
                Some(LabMessage::OpenPalette)
            }
            _ if typing => None,
            _ if builder_message.is_some() => builder_message,
            Key::Character(character) if command && character.eq_ignore_ascii_case("z") => {
                Some(if shift { LabMessage::Redo } else { LabMessage::Undo })
            }
            Key::Character(character) if command && !shift && character.eq_ignore_ascii_case("y") => {
                Some(LabMessage::Redo)
            }
            Key::Named(NamedKey::Delete | NamedKey::Backspace) if plain => Some(LabMessage::RemoveSelected),
            Key::Named(NamedKey::Escape) if plain => Some(LabMessage::Dismiss),
            Key::Named(NamedKey::Home) if plain => Some(LabMessage::FitView),
            Key::Named(NamedKey::Space) if plain && self.lab.run_active() => Some(LabMessage::TogglePause),
            _ => None,
        };

        if let Some(message) = message {
            self.apply(vec![message]);
        }
    }

    fn builder_key(&self, key: &Key, command: bool, shift: bool, plain: bool) -> Option<LabMessage> {
        let single_keys = plain && self.lab.builder_single_keys();

        match key {
            Key::Character(character) if command && character.eq_ignore_ascii_case("z") => {
                Some(if shift { LabMessage::BuilderRedo } else { LabMessage::BuilderUndo })
            }
            Key::Character(character) if command && !shift && character.eq_ignore_ascii_case("y") => {
                Some(LabMessage::BuilderRedo)
            }
            Key::Named(NamedKey::Delete | NamedKey::Backspace) if plain => Some(LabMessage::BuilderDelete),
            Key::Named(NamedKey::Escape) if plain => Some(LabMessage::BuilderEscape),
            Key::Character(character) if single_keys => match character.to_lowercase().as_str() {
                "[" => Some(LabMessage::BuilderStepSelection(-1)),
                "]" => Some(LabMessage::BuilderStepSelection(1)),
                "l" => Some(LabMessage::BuilderLink),
                "1" => Some(LabMessage::BuilderBondOrder(1)),
                "2" => Some(LabMessage::BuilderBondOrder(2)),
                "3" => Some(LabMessage::BuilderBondOrder(3)),
                letter @ ("h" | "b" | "c" | "n" | "o" | "f" | "p" | "s" | "i") => {
                    Some(LabMessage::BuilderAddElement(letter.to_uppercase()))
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn touch(&mut self, touch: Touch) {
        let location = self.bench_point(self.logical(touch.location));

        match touch.phase {
            TouchPhase::Started => self.bench_camera.touch_down(touch.id, location),
            TouchPhase::Moved => self.bench_camera.touch_move(touch.id, location),
            TouchPhase::Ended | TouchPhase::Cancelled => self.bench_camera.touch_up(touch.id),
        }

        self.window.request_redraw();
    }

    fn pick(&self, cursor: DVec2) -> Option<HoveredUnit> {
        self.bench_scene
            .pick(&self.bench_camera, self.bench_point(cursor))
            .map(|unit| HoveredUnit { unit_id: unit.id.clone(), substance_id: unit.substance_id.clone() })
    }

    fn update_cursor_icon(&mut self) {
        let icon = match self.cursor {
            Some(_) if self.bench_camera.is_dragging() || self.clicks.is_pressed() => CursorIcon::Grabbing,
            Some(cursor) if self.ui.covers(cursor.x as f32, cursor.y as f32) => self.ui.cursor().unwrap_or_default(),
            Some(cursor)
                if self.over_bench(cursor) && (self.lab.hovered.is_some() || self.lab.builder_hovered.is_some()) =>
            {
                CursorIcon::Pointer
            }
            Some(cursor) if self.over_bench(cursor) => CursorIcon::Grab,
            _ => CursorIcon::Default,
        };

        if icon != self.cursor_icon {
            self.cursor_icon = icon;
            self.window.set_cursor(icon);
        }
    }

    fn follow_text_input(&mut self) {
        let wanted = self.ui.wants_text_input();

        if wanted != self.ime_allowed {
            self.ime_allowed = wanted;
            self.window.set_ime_allowed(wanted);
        }

        if wanted && let Some(area) = self.ui.ime_area() {
            self.window.set_ime_cursor_area(
                LogicalPosition::new(f64::from(area.left), f64::from(area.top)),
                LogicalSize::new(f64::from(area.width), f64::from(area.height)),
            );
        }
    }

    fn publish_access(&mut self) {
        if self.access_dirty {
            self.access_dirty = false;

            let ui = &self.ui;

            self.access.update_if_active(|| ui.access_update(Self::TITLE));
        }
    }

    fn request_frame(&mut self) {
        self.needs_present = true;
        self.window.request_redraw();
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        self.presented_last_frame = false;

        if size.width == 0 || size.height == 0 {
            self.frame_clock = FrameClock::default();
            return;
        }

        self.scene_surface.resize(&self.gpu, size.width, size.height);
        self.fit_renderer_to_surface();
        self.fit_ui_to_surface();
        self.request_frame();
    }

    fn change_scale_factor(&mut self) {
        self.refresh_interval = Self::monitor_refresh_interval(&self.window);
        self.fit_renderer_to_surface();
        self.fit_ui_to_surface();
        self.request_frame();
    }

    fn fit_renderer_to_surface(&mut self) {
        let scale = self.window.scale_factor();
        let area = Self::bench_area(self.scene_surface.size(), scale);
        let level = self.quality_governor.level();
        let resolution_scale = Self::resolution_scale(&self.window, level.resolution_scale);
        let (viewport_width, viewport_height) = Self::bench_viewport(area, scale);

        self.bench_renderer.fit(&self.gpu, area, resolution_scale, level.tier);
        self.bench_camera.resize(viewport_width, viewport_height);
    }

    fn fit_ui_to_surface(&mut self) {
        let (width, height) = self.logical_size();

        self.ui.resize(width, height, self.window.scale_factor() as f32);
    }

    fn logical_size(&self) -> (f32, f32) {
        let (width, height) = self.scene_surface.size();
        let scale = self.window.scale_factor();

        ((f64::from(width) / scale) as f32, (f64::from(height) / scale) as f32)
    }

    fn bench_area((surface_width, surface_height): (u32, u32), scale: f64) -> BenchArea {
        let logical_width = (f64::from(surface_width) / scale) as f32;
        let bar_height = if logical_width < ShellStyle::COMPACT_WIDTH {
            0.0
        } else if logical_width < ShellStyle::DESKTOP_WIDTH {
            DesignTokens::UNTIL_DESKTOP_BAR_HEIGHT
        } else {
            DesignTokens::BAR_HEIGHT
        };
        let top = (f64::from(bar_height) * scale).round() as u32;

        BenchArea { surface_width, surface_height, top: top.min(surface_height.saturating_sub(1)) }
    }

    fn bench_viewport(area: BenchArea, scale: f64) -> (f64, f64) {
        (f64::from(area.width()) / scale, f64::from(area.height()) / scale)
    }

    fn bench_top(&self) -> f64 {
        f64::from(self.bench_renderer.area().top) / self.window.scale_factor()
    }

    fn over_bench(&self, cursor: DVec2) -> bool {
        cursor.y >= self.bench_top()
    }

    fn bench_point(&self, cursor: DVec2) -> DVec2 {
        DVec2::new(cursor.x, cursor.y - self.bench_top())
    }

    fn logical(&self, position: PhysicalPosition<f64>) -> DVec2 {
        let position = position.to_logical::<f64>(self.window.scale_factor());

        DVec2::new(position.x, position.y)
    }

    fn resolution_scale(window: &Window, level_scale: f64) -> f64 {
        (Self::LARGEST_PIXEL_RATIO / window.scale_factor()).min(1.0) * level_scale
    }

    fn monitor_refresh_interval(window: &Window) -> Option<Duration> {
        window
            .current_monitor()
            .and_then(|monitor| monitor.refresh_rate_millihertz())
            .filter(|millihertz| *millihertz >= Self::SLOWEST_REFRESH_MILLIHERTZ)
            .map(|millihertz| Duration::from_secs_f64(1000.0 / f64::from(millihertz)))
    }

    fn camera_button(button: winit::event::MouseButton) -> Option<MouseButton> {
        match button {
            winit::event::MouseButton::Left => Some(MouseButton::Left),
            winit::event::MouseButton::Middle => Some(MouseButton::Middle),
            winit::event::MouseButton::Right => Some(MouseButton::Right),
            winit::event::MouseButton::Back
            | winit::event::MouseButton::Forward
            | winit::event::MouseButton::Other(_) => None,
        }
    }

    fn system_dark(window: &Window) -> bool {
        match window.theme() {
            Some(theme) => theme == Theme::Dark,
            None => Self::portal_dark(),
        }
    }

    #[cfg(target_os = "linux")]
    fn portal_dark() -> bool {
        crate::portal_theme::PortalTheme::prefers_dark().unwrap_or(false)
    }

    #[cfg(not(target_os = "linux"))]
    fn portal_dark() -> bool {
        false
    }

    fn look_for(dark: bool) -> Look {
        if dark { Look::dark() } else { Look::light() }
    }

    fn show_maximized(&self) {
        self.window.set_maximized(true);
        self.window.set_visible(true);
        self.window.set_maximized(true);
        self.window.request_redraw();
    }
}
