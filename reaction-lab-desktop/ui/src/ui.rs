use std::collections::{HashMap, HashSet};
use std::time::Instant;

use accesskit::{Action, ActionData, ActionRequest, TreeUpdate};
use winit::event::{ElementState, Ime, KeyEvent, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::CursorIcon;

use crate::access_tree_builder::AccessTreeBuilder;
use crate::draw_list_builder::DrawListBuilder;
use crate::element::Element;
use crate::element_key::ElementKey;
use crate::field_display::FieldDisplay;
use crate::field_edit::FieldEdit;
use crate::field_state::FieldState;
use crate::focus_navigator::FocusNavigator;
use crate::font_library::FontLibrary;
use crate::frame_node::FrameNode;
use crate::frame_resolver::FrameResolver;
use crate::frame_setup::FrameSetup;
use crate::hit_tester::HitTester;
use crate::interaction_state::InteractionState;
use crate::key_press::KeyPress;
use crate::laid_out_content::LaidOutContent;
use crate::laid_out_node::LaidOutNode;
use crate::layout_pass::LayoutPass;
use crate::paint_animation::PaintAnimation;
use crate::pointer_drag::PointerDrag;
use crate::rgba::Rgba;
use crate::scrollbar_geometry::ScrollbarGeometry;
use crate::slide_phase::SlidePhase;
use crate::text_cache::TextCache;
use crate::text_layouter::TextLayouter;
use crate::text_masks::TextMasks;
use crate::ui_backdrop::UiBackdrop;
use crate::ui_clipboard::UiClipboard;
use crate::ui_rect::UiRect;
use crate::ui_renderer::UiRenderer;
use crate::ui_response::UiResponse;
use crate::ui_settings::UiSettings;

pub struct Ui<Message> {
    fonts: FontLibrary,
    text: TextCache,
    root: Option<Element<Message>>,
    nodes: Vec<LaidOutNode<Message>>,
    frames: Vec<FrameNode>,
    width: f32,
    height: f32,
    scale: f32,
    settings: UiSettings,
    scroll_offsets: HashMap<ElementKey, f32>,
    fields: HashMap<ElementKey, FieldState>,
    animations: HashMap<ElementKey, PaintAnimation>,
    seen: HashSet<ElementKey>,
    autofocused: HashSet<ElementKey>,
    overflowing: HashSet<ElementKey>,
    interaction: InteractionState,
    clipboard: Option<Box<dyn UiClipboard>>,
    pending_scroll: Option<ElementKey>,
    needs_layout: bool,
    renderer: UiRenderer,
}

impl<Message: Clone> Ui<Message> {
    const SLOP_PIXELS: f32 = 4.0;
    const PIXELS_PER_WHEEL_NOTCH: f32 = 100.0;
    const DEFAULT_WHEEL_LINES: f32 = 3.0;

    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        Self {
            fonts: FontLibrary::default(),
            text: TextCache::default(),
            root: None,
            nodes: Vec::new(),
            frames: Vec::new(),
            width: 1.0,
            height: 1.0,
            scale: 1.0,
            settings: UiSettings::default(),
            scroll_offsets: HashMap::new(),
            fields: HashMap::new(),
            animations: HashMap::new(),
            seen: HashSet::new(),
            autofocused: HashSet::new(),
            overflowing: HashSet::new(),
            interaction: InteractionState::default(),
            clipboard: None,
            pending_scroll: None,
            needs_layout: true,
            renderer: UiRenderer::new(device, format),
        }
    }

    pub fn set_clipboard(&mut self, clipboard: Box<dyn UiClipboard>) {
        self.clipboard = Some(clipboard);
    }

    pub fn set_settings(&mut self, settings: UiSettings) {
        self.settings = settings;
    }

    pub fn set_root(&mut self, root: Element<Message>) {
        self.root = Some(root);
        self.needs_layout = true;
    }

    pub fn resize(&mut self, width: f32, height: f32, scale: f32) {
        if (width, height, scale) != (self.width, self.height, self.scale) {
            self.width = width;
            self.height = height;
            self.scale = scale;
            self.needs_layout = true;
        }
    }

    pub fn focused(&self) -> Option<ElementKey> {
        self.interaction.focused
    }

    pub fn focus(&mut self, key: Option<ElementKey>, visible: bool) {
        self.interaction.focused = key;
        self.interaction.focus_visible = visible;
    }

    pub fn wants_text_input(&self) -> bool {
        self.focused_index().is_some_and(|index| matches!(self.nodes[index].content, LaidOutContent::Field(_)))
    }

    pub fn scroll_into_view(&mut self, key: ElementKey) {
        self.pending_scroll = Some(key);
        self.needs_layout = true;
    }

    pub fn rect_of(&self, key: ElementKey) -> Option<UiRect> {
        self.index_of(key).map(|index| self.frames[index].rect)
    }

    pub fn update(&mut self, now: Instant) -> bool {
        if self.needs_layout {
            self.lay_out();
        }

        self.resolve_frames(now);

        self.animations.values().any(|animation| !animation.finished_at(now))
    }

    pub fn covers(&self, left: f32, top: f32) -> bool {
        HitTester::target(&self.nodes, &self.frames, (left, top)).is_some()
    }

    pub fn cursor(&self) -> Option<CursorIcon> {
        if matches!(self.interaction.drag, Some(PointerDrag::Scrollbar { .. })) {
            return Some(CursorIcon::Default);
        }

        let point = self.interaction.pointer?;
        let index = HitTester::target(&self.nodes, &self.frames, point)?;

        Some(
            HitTester::chain(&self.nodes, index)
                .into_iter()
                .find_map(|node| self.nodes[node].behavior.cursor.filter(|_| !self.nodes[node].behavior.disabled))
                .unwrap_or(CursorIcon::Default),
        )
    }

    pub fn ime_area(&self) -> Option<UiRect> {
        let index = self.focused_index()?;
        let LaidOutContent::Field(field) = &self.nodes[index].content else {
            return None;
        };
        let state = self.fields.get(&self.nodes[index].identity)?;
        let (block, _) = FieldDisplay::block_of(field, Some(state));
        let buffer = self.text.get(TextLayouter::hash_of(&block), None)?;
        let content = self.frames[index].content_rect;

        Some(UiRect::new(
            content.left - state.scroll + FieldDisplay::caret_left(buffer, state.caret),
            content.top,
            1.0,
            content.height,
        ))
    }

    pub fn handle_event(&mut self, event: &WindowEvent, now: Instant) -> UiResponse<Message> {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.pointer_moved((position.x as f32 / self.scale, position.y as f32 / self.scale))
            }
            WindowEvent::CursorLeft { .. } => {
                self.interaction.pointer = None;

                let mut response = UiResponse { redraw: true, ..UiResponse::default() };

                response.messages = self.hover_messages(Vec::new());
                response.messages.extend(self.track_messages(&[], None));

                response
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                self.pressed(now)
            }
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => self.released(),
            WindowEvent::MouseWheel { delta, .. } => self.wheel(*delta),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => self.key_pressed(event),
            WindowEvent::ModifiersChanged(modifiers) => {
                self.interaction.modifiers = modifiers.state();

                UiResponse::default()
            }
            WindowEvent::Ime(ime) => self.ime(ime),
            WindowEvent::Focused(false) => {
                self.interaction.pressed = None;
                self.interaction.drag = None;

                UiResponse { redraw: true, ..UiResponse::default() }
            }
            _ => UiResponse::default(),
        }
    }

    pub fn handle_action(&mut self, request: &ActionRequest) -> UiResponse<Message> {
        let key = ElementKey(request.target_node.0);
        let mut response = UiResponse { consumed: true, redraw: true, ..UiResponse::default() };
        let Some(index) = self.index_of(key) else {
            return response;
        };

        match request.action {
            Action::Click => {
                if let Some(message) =
                    self.nodes[index].behavior.on_click.clone().filter(|_| !self.nodes[index].behavior.disabled)
                {
                    response.messages.push(message);
                } else if FocusNavigator::focusable(&self.nodes[index]) {
                    self.focus(Some(key), true);
                }
            }
            Action::Expand | Action::Collapse => {
                let wanted = request.action == Action::Expand;

                if self.nodes[index].access.expanded.is_some_and(|expanded| expanded != wanted)
                    && let Some(message) =
                        self.nodes[index].behavior.on_click.clone().filter(|_| !self.nodes[index].behavior.disabled)
                {
                    response.messages.push(message);
                }
            }
            Action::Increment | Action::Decrement => {
                let step = if request.action == Action::Increment { NamedKey::ArrowRight } else { NamedKey::ArrowLeft };
                let press = KeyPress { key: Key::Named(step), modifiers: ModifiersState::empty(), repeat: false };

                if let Some(handler) = self.nodes[index].behavior.on_key.clone()
                    && let Some(message) = handler(&press)
                {
                    response.messages.push(message);
                }
            }
            Action::Focus => self.focus(Some(key), true),
            Action::SetValue => {
                if let (Some(ActionData::Value(value)), LaidOutContent::Field(field)) =
                    (&request.data, &self.nodes[index].content)
                {
                    let message = (field.on_input)(value.to_string());
                    let state = self.fields.entry(key).or_default();

                    state.caret = value.len();
                    state.anchor = state.caret;
                    response.messages.push(message);
                }
            }
            Action::ScrollIntoView => self.scroll_into_view(key),
            _ => {}
        }

        response
    }

    pub fn access_update(&self, window_label: &str) -> TreeUpdate {
        AccessTreeBuilder::update(&self.nodes, &self.frames, self.interaction.focused, self.scale, window_label)
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface_size: (u32, u32),
        backdrop: Option<UiBackdrop>,
        page_color: Rgba,
    ) {
        let builder = DrawListBuilder {
            text: &self.text,
            fields: &self.fields,
            scroll_offsets: &self.scroll_offsets,
            scale: self.scale,
            viewport: UiRect::new(0.0, 0.0, surface_size.0 as f32, surface_size.1 as f32),
        };
        let mut masks = TextMasks { atlas: &mut self.renderer.mask_atlas, fonts: &mut self.fonts, queue };
        let list = builder.build(&self.nodes, &self.frames, &mut masks);
        let setup = FrameSetup {
            surface_size,
            backdrop: backdrop.map(|backdrop| (backdrop.placement, self.scale, backdrop.bench_background)),
            page_color,
        };

        self.renderer.prepare(device, queue, list, setup);
    }

    pub fn render(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        backdrop: Option<&wgpu::TextureView>,
    ) {
        self.renderer.render(device, encoder, target, backdrop);
    }

    fn lay_out(&mut self) {
        let Some(root) = self.root.clone() else {
            return;
        };

        self.nodes = LayoutPass {
            fonts: &mut self.fonts,
            text: &mut self.text,
            scroll_offsets: &self.scroll_offsets,
            overflowing: &self.overflowing,
        }
        .run(root.clone(), self.width, self.height);
        self.needs_layout = false;

        let overflowing: HashSet<ElementKey> = self
            .nodes
            .iter()
            .filter(|node| node.scroll_gutter > 0.0 && node.scroll_extent.is_some_and(|extent| extent > 0.5))
            .map(|node| node.identity)
            .collect();

        if overflowing != self.overflowing {
            self.overflowing = overflowing;
            self.nodes = LayoutPass {
                fonts: &mut self.fonts,
                text: &mut self.text,
                scroll_offsets: &self.scroll_offsets,
                overflowing: &self.overflowing,
            }
            .run(root, self.width, self.height);
        }

        if let Some(key) = self.pending_scroll.take()
            && self.scroll_node_into_view(key)
            && let Some(root) = self.root.clone()
        {
            self.nodes = LayoutPass {
                fonts: &mut self.fonts,
                text: &mut self.text,
                scroll_offsets: &self.scroll_offsets,
                overflowing: &self.overflowing,
            }
            .run(root, self.width, self.height);
        }

        self.prepare_fields();
        self.apply_autofocus();
    }

    fn resolve_frames(&mut self, now: Instant) {
        self.frames = FrameResolver {
            interaction: &self.interaction,
            animations: &mut self.animations,
            seen: &self.seen,
            reduced_motion: self.settings.reduced_motion,
            now,
        }
        .resolve(&self.nodes);

        let hovered = self.hover_chain();

        if hovered != self.interaction.hovered {
            self.interaction.hovered = hovered;
            self.frames = FrameResolver {
                interaction: &self.interaction,
                animations: &mut self.animations,
                seen: &self.seen,
                reduced_motion: self.settings.reduced_motion,
                now,
            }
            .resolve(&self.nodes);
        }

        self.seen = self.nodes.iter().map(|node| node.identity).collect();
        self.animations.retain(|key, _| self.seen.contains(key));
        self.follow_carets();
    }

    fn prepare_fields(&mut self) {
        for node in &self.nodes {
            if let LaidOutContent::Field(field) = &node.content {
                let state = self.fields.entry(node.identity).or_default();

                state.clamped_to(&field.value);

                let (block, _) = FieldDisplay::block_of(field, Some(state));

                self.text.buffer(&mut self.fonts, &block, TextLayouter::hash_of(&block), None);
            }
        }

        let present: HashSet<ElementKey> = self.nodes.iter().map(|node| node.identity).collect();

        self.fields.retain(|key, _| present.contains(key));
    }

    fn follow_carets(&mut self) {
        for (node, frame) in self.nodes.iter().zip(&self.frames) {
            let LaidOutContent::Field(field) = &node.content else {
                continue;
            };
            let Some(state) = self.fields.get_mut(&node.identity) else {
                continue;
            };
            let (block, _) = FieldDisplay::block_of(field, Some(state));
            let Some(buffer) = self.text.get(TextLayouter::hash_of(&block), None) else {
                continue;
            };
            let caret = FieldDisplay::caret_left(buffer, state.caret);
            let width = frame.content_rect.width / frame.scale;
            let (text_width, _) = TextLayouter::extent_of(buffer);

            if caret - state.scroll > width {
                state.scroll = caret - width;
            } else if caret < state.scroll {
                state.scroll = caret;
            }

            state.scroll = state.scroll.clamp(0.0, (text_width - width).max(0.0));
        }
    }

    fn apply_autofocus(&mut self) {
        let wanted: HashSet<ElementKey> = self
            .nodes
            .iter()
            .filter(|node| node.behavior.autofocus && !node.hidden)
            .map(|node| node.identity)
            .collect();

        if let Some(newest) = self
            .nodes
            .iter()
            .rev()
            .find(|node| wanted.contains(&node.identity) && !self.autofocused.contains(&node.identity))
        {
            self.interaction.focused = Some(newest.identity);
        }

        self.autofocused = wanted;
    }

    fn scroll_node_into_view(&mut self, key: ElementKey) -> bool {
        let Some(index) = self.index_of(key) else {
            return false;
        };
        let Some(container) =
            HitTester::chain(&self.nodes, index).into_iter().skip(1).find(|&node| self.nodes[node].behavior.scrolls)
        else {
            return false;
        };
        let viewport = self.nodes[container].clip.intersection(&self.nodes[container].rect);
        let target = self.nodes[index].rect;
        let identity = self.nodes[container].identity;
        let extent = self.nodes[container].scroll_extent.unwrap_or(0.0);
        let current = self.scroll_offsets.get(&identity).copied().unwrap_or(0.0);
        let next = if target.top < viewport.top {
            current - (viewport.top - target.top)
        } else if target.bottom() > viewport.bottom() {
            current + (target.bottom() - viewport.bottom())
        } else {
            current
        }
        .clamp(0.0, extent);

        self.scroll_offsets.insert(identity, next);

        next != current
    }

    fn index_of(&self, key: ElementKey) -> Option<usize> {
        self.nodes.iter().position(|node| node.identity == key)
    }

    fn focused_index(&self) -> Option<usize> {
        self.interaction.focused.and_then(|key| self.index_of(key))
    }

    fn hover_chain(&self) -> Vec<ElementKey> {
        self.interaction
            .pointer
            .and_then(|point| HitTester::target(&self.nodes, &self.frames, point))
            .map(|index| {
                HitTester::chain(&self.nodes, index).into_iter().map(|node| self.nodes[node].identity).collect()
            })
            .unwrap_or_default()
    }

    fn track_messages(&mut self, chain: &[ElementKey], point: Option<(f32, f32)>) -> Vec<Message> {
        let targets: Vec<ElementKey> = chain
            .iter()
            .copied()
            .filter(|key| self.index_of(*key).is_some_and(|index| self.nodes[index].behavior.on_track.is_some()))
            .collect();
        let mut messages = Vec::new();

        for key in &self.interaction.track_targets {
            if !targets.contains(key)
                && let Some(handler) = self.index_of(*key).and_then(|index| self.nodes[index].behavior.on_track.clone())
            {
                messages.push(handler(None));
            }
        }

        if let Some(point) = point {
            for key in &targets {
                if let Some(index) = self.index_of(*key)
                    && let Some(handler) = self.nodes[index].behavior.on_track.clone()
                {
                    let rect = self.frames[index].rect;
                    let fraction =
                        if rect.width > 0.0 { ((point.0 - rect.left) / rect.width).clamp(0.0, 1.0) } else { 0.0 };

                    messages.push(handler(Some(fraction)));
                }
            }
        }

        self.interaction.track_targets = targets;

        messages
    }

    fn hover_messages(&mut self, chain: Vec<ElementKey>) -> Vec<Message> {
        let targets: Vec<ElementKey> = chain
            .iter()
            .copied()
            .filter(|key| self.index_of(*key).is_some_and(|index| self.nodes[index].behavior.on_hover.is_some()))
            .collect();
        let mut messages = Vec::new();

        for key in &self.interaction.hover_targets {
            if !targets.contains(key)
                && let Some(handler) = self.index_of(*key).and_then(|index| self.nodes[index].behavior.on_hover.clone())
            {
                messages.push(handler(false));
            }
        }

        for key in &targets {
            if !self.interaction.hover_targets.contains(key)
                && let Some(handler) = self.index_of(*key).and_then(|index| self.nodes[index].behavior.on_hover.clone())
            {
                messages.push(handler(true));
            }
        }

        self.interaction.hover_targets = targets;

        messages
    }

    fn pointer_moved(&mut self, point: (f32, f32)) -> UiResponse<Message> {
        let mut response = UiResponse::default();

        self.interaction.pointer = Some(point);

        if let Some(drag) = self.interaction.drag {
            if let PointerDrag::Sliding(key) = drag
                && let Some(index) = self.index_of(key)
                && let Some(message) = self.slide_message(index, point, SlidePhase::Move)
            {
                response.messages.push(message);
            }

            self.continue_drag(drag, point);
            response.consumed = true;
            response.redraw = true;
        }

        let chain = self.hover_chain();

        if chain != self.interaction.hovered {
            response.redraw = true;
        }

        response.messages.extend(self.track_messages(&chain, Some(point)));
        response.messages.extend(self.hover_messages(chain));
        response.consumed |= self.covers(point.0, point.1);

        response
    }

    fn pressed(&mut self, now: Instant) -> UiResponse<Message> {
        let Some(point) = self.interaction.pointer else {
            return UiResponse::default();
        };
        let Some(index) = HitTester::target(&self.nodes, &self.frames, point) else {
            let blurred = self.interaction.focused.take().is_some();

            return UiResponse { redraw: blurred, ..UiResponse::default() };
        };
        let repeated = self.interaction.last_press.is_some_and(|(at, position)| {
            now.duration_since(at).as_secs_f32() <= self.settings.double_click_seconds
                && (position.0 - point.0).abs() <= Self::SLOP_PIXELS
                && (position.1 - point.1).abs() <= Self::SLOP_PIXELS
        });

        self.interaction.click_count = if repeated { self.interaction.click_count + 1 } else { 1 };
        self.interaction.last_press = Some((now, point));

        let chain = HitTester::chain(&self.nodes, index);

        if let Some(&slider) = chain
            .iter()
            .find(|&&node| self.nodes[node].behavior.on_slide.is_some() && !self.nodes[node].behavior.disabled)
        {
            self.interaction.focused = FocusNavigator::focus_target(&self.nodes, index);
            self.interaction.focus_visible = false;
            self.interaction.drag = Some(PointerDrag::Sliding(self.nodes[slider].identity));

            return UiResponse {
                messages: self.slide_message(slider, point, SlidePhase::Start).into_iter().collect(),
                consumed: true,
                redraw: true,
            };
        }

        if let Some(drag) = self.scrollbar_drag(&chain, point) {
            self.interaction.drag = Some(drag);

            return UiResponse { consumed: true, redraw: true, ..UiResponse::default() };
        }

        self.interaction.focused = FocusNavigator::focus_target(&self.nodes, index);
        self.interaction.focus_visible = false;

        if let Some(&field_index) =
            chain.iter().find(|&&node| matches!(self.nodes[node].content, LaidOutContent::Field(_)))
        {
            self.place_caret(field_index, point, self.interaction.modifiers.shift_key());

            if self.interaction.click_count == 2
                && let LaidOutContent::Field(field) = &self.nodes[field_index].content
                && let Some(state) = self.fields.get_mut(&self.nodes[field_index].identity)
            {
                FieldEdit::select_word_at(&field.value, state, state.caret);
            } else if self.interaction.click_count >= 3
                && let LaidOutContent::Field(field) = &self.nodes[field_index].content
                && let Some(state) = self.fields.get_mut(&self.nodes[field_index].identity)
            {
                FieldEdit::select_all(&field.value, state);
            }

            self.interaction.drag = Some(PointerDrag::Selecting(self.nodes[field_index].identity));
        }

        self.interaction.pressed = chain
            .iter()
            .find(|&&node| self.nodes[node].behavior.on_click.is_some() && !self.nodes[node].behavior.disabled)
            .map(|&node| self.nodes[node].identity);

        UiResponse { consumed: true, redraw: true, ..UiResponse::default() }
    }

    fn released(&mut self) -> UiResponse<Message> {
        let pressed = self.interaction.pressed.take();
        let drag = self.interaction.drag.take();
        let dragged = drag.is_some();
        let mut response = UiResponse {
            redraw: pressed.is_some() || dragged,
            consumed: pressed.is_some() || dragged,
            ..UiResponse::default()
        };

        if let (Some(PointerDrag::Sliding(key)), Some(point)) = (drag, self.interaction.pointer)
            && let Some(index) = self.index_of(key)
            && let Some(message) = self.slide_message(index, point, SlidePhase::End)
        {
            response.messages.push(message);

            return response;
        }
        let Some(point) = self.interaction.pointer else {
            return response;
        };

        response.consumed |= self.covers(point.0, point.1);

        if let Some(pressed) = pressed
            && let Some(index) = HitTester::target(&self.nodes, &self.frames, point)
            && let Some(node) =
                HitTester::chain(&self.nodes, index).into_iter().find(|&node| self.nodes[node].identity == pressed)
            && let Some(message) = self.nodes[node].behavior.on_click.clone()
        {
            response.messages.push(message);
        }

        response
    }

    fn wheel(&mut self, delta: MouseScrollDelta) -> UiResponse<Message> {
        let Some(point) = self.interaction.pointer else {
            return UiResponse::default();
        };
        let Some(index) = HitTester::target(&self.nodes, &self.frames, point) else {
            return UiResponse::default();
        };
        let lines = if self.settings.wheel_lines > 0.0 { self.settings.wheel_lines } else { Self::DEFAULT_WHEEL_LINES };
        let pixels = match delta {
            MouseScrollDelta::LineDelta(_, notches) => {
                -notches * Self::PIXELS_PER_WHEEL_NOTCH * lines / Self::DEFAULT_WHEEL_LINES
            }
            MouseScrollDelta::PixelDelta(position) => -(position.y as f32) / self.scale,
        };

        for node in HitTester::chain(&self.nodes, index) {
            let Some(extent) = self.nodes[node].scroll_extent.filter(|extent| *extent > 0.0) else {
                continue;
            };
            let identity = self.nodes[node].identity;
            let current = self.scroll_offsets.get(&identity).copied().unwrap_or(0.0);
            let next = (current + pixels).clamp(0.0, extent);

            if next != current {
                self.scroll_offsets.insert(identity, next);
                self.needs_layout = true;

                return UiResponse { consumed: true, redraw: true, ..UiResponse::default() };
            }
        }

        UiResponse { consumed: true, ..UiResponse::default() }
    }

    fn key_pressed(&mut self, event: &KeyEvent) -> UiResponse<Message> {
        let press =
            KeyPress { key: event.logical_key.clone(), modifiers: self.interaction.modifiers, repeat: event.repeat };
        let handled = UiResponse { consumed: true, redraw: true, ..UiResponse::default() };

        if press.is_named(NamedKey::Tab) && !press.modifiers.control_key() && !press.modifiers.alt_key() {
            let next =
                FocusNavigator::next(&self.nodes, &self.frames, self.interaction.focused, press.modifiers.shift_key());

            self.focus(next, true);

            if let Some(next) = next {
                self.scroll_into_view(next);
            }

            return handled;
        }

        if let Some(index) = self.focused_index()
            && matches!(self.nodes[index].content, LaidOutContent::Field(_))
            && let Some(handler) = self.nodes[index].behavior.on_key.clone()
            && let Some(own_key_message) = handler(&press)
        {
            return UiResponse { messages: vec![own_key_message], ..handled };
        }

        if let Some(index) = self.focused_index()
            && matches!(self.nodes[index].content, LaidOutContent::Field(_))
            && let Some(response) = self.edit_field(index, &press, event.text.as_deref())
        {
            return response;
        }

        let start = self.focused_index().unwrap_or_else(|| HitTester::modal_floor(&self.nodes, &self.frames));

        if start < self.nodes.len() {
            for node in HitTester::chain(&self.nodes, start) {
                if let Some(handler) = self.nodes[node].behavior.on_key.clone()
                    && let Some(message) = handler(&press)
                {
                    return UiResponse { messages: vec![message], ..handled };
                }
            }

            if (press.is_named(NamedKey::Enter) || press.is_named(NamedKey::Space))
                && self.interaction.focused.is_some()
                && !matches!(self.nodes[start].content, LaidOutContent::Field(_))
                && let Some(message) =
                    self.nodes[start].behavior.on_click.clone().filter(|_| !self.nodes[start].behavior.disabled)
            {
                return UiResponse { messages: vec![message], ..handled };
            }

            if press.is_named(NamedKey::Escape)
                && let Some(message) = HitTester::chain(&self.nodes, start)
                    .into_iter()
                    .find_map(|node| self.nodes[node].behavior.on_dismiss.clone())
                    .or_else(|| {
                        self.nodes
                            .iter()
                            .rev()
                            .find_map(|node| node.behavior.on_dismiss.clone().filter(|_| node.behavior.modal))
                    })
            {
                return UiResponse { messages: vec![message], ..handled };
            }
        }

        UiResponse::default()
    }

    fn edit_field(&mut self, index: usize, press: &KeyPress, typed: Option<&str>) -> Option<UiResponse<Message>> {
        let node = &self.nodes[index];
        let LaidOutContent::Field(field) = &node.content else {
            return None;
        };
        let value = field.value.clone();
        let on_input = field.on_input.clone();
        let state = self.fields.entry(node.identity).or_default();
        let command = press.command();
        let shift = press.modifiers.shift_key();
        let by_word = command || press.modifiers.alt_key();
        let moved = UiResponse { consumed: true, redraw: true, ..UiResponse::default() };

        state.clamped_to(&value);

        let edited = match &press.key {
            Key::Named(NamedKey::Backspace) => FieldEdit::delete_backward(&value, state, by_word),
            Key::Named(NamedKey::Delete) => FieldEdit::delete_forward(&value, state, by_word),
            Key::Named(NamedKey::ArrowLeft) => {
                FieldEdit::move_caret(&value, state, false, by_word, shift);

                return Some(moved);
            }
            Key::Named(NamedKey::ArrowRight) => {
                FieldEdit::move_caret(&value, state, true, by_word, shift);

                return Some(moved);
            }
            Key::Named(NamedKey::Home) => {
                FieldEdit::move_to_edge(&value, state, false, shift);

                return Some(moved);
            }
            Key::Named(NamedKey::End) => {
                FieldEdit::move_to_edge(&value, state, true, shift);

                return Some(moved);
            }
            Key::Character(character) if command && character.eq_ignore_ascii_case("a") => {
                FieldEdit::select_all(&value, state);

                return Some(moved);
            }
            Key::Character(character) if command && character.eq_ignore_ascii_case("c") => {
                let (start, end) = state.selection();

                if start != end
                    && let Some(clipboard) = &mut self.clipboard
                {
                    clipboard.write(&value[start..end]);
                }

                return Some(moved);
            }
            Key::Character(character) if command && character.eq_ignore_ascii_case("x") => {
                let (start, end) = state.selection();

                if start == end {
                    return Some(moved);
                }

                if let Some(clipboard) = &mut self.clipboard {
                    clipboard.write(&value[start..end]);
                }

                Some(FieldEdit::insert(&value, state, ""))
            }
            Key::Character(character) if command && character.eq_ignore_ascii_case("v") => {
                let pasted = self.clipboard.as_mut().and_then(|clipboard| clipboard.read()).unwrap_or_default();
                let single_line: String = pasted.chars().filter(|character| !character.is_control()).collect();
                let state = self.fields.entry(self.nodes[index].identity).or_default();

                Some(FieldEdit::insert(&value, state, &single_line))
            }
            Key::Character(character) if command && character.eq_ignore_ascii_case("z") => FieldEdit::undo(state),
            _ if command || press.modifiers.alt_key() => return None,
            _ => {
                let text = typed.filter(|text| !text.is_empty() && !text.chars().any(char::is_control))?;

                Some(FieldEdit::insert(&value, state, text))
            }
        };

        Some(match edited {
            Some(new_value) => UiResponse { messages: vec![on_input(new_value)], ..moved },
            None => moved,
        })
    }

    fn ime(&mut self, ime: &Ime) -> UiResponse<Message> {
        let Some(index) = self.focused_index() else {
            return UiResponse::default();
        };
        let LaidOutContent::Field(field) = &self.nodes[index].content else {
            return UiResponse::default();
        };
        let value = field.value.clone();
        let on_input = field.on_input.clone();
        let state = self.fields.entry(self.nodes[index].identity).or_default();
        let handled = UiResponse { consumed: true, redraw: true, ..UiResponse::default() };

        match ime {
            Ime::Preedit(text, _) => {
                state.preedit = (!text.is_empty()).then(|| text.clone());
                self.needs_layout = true;

                handled
            }
            Ime::Commit(text) => {
                state.preedit = None;
                self.needs_layout = true;

                UiResponse { messages: vec![on_input(FieldEdit::insert(&value, state, text))], ..handled }
            }
            Ime::Enabled | Ime::Disabled => UiResponse::default(),
        }
    }

    fn place_caret(&mut self, index: usize, point: (f32, f32), extend: bool) {
        let LaidOutContent::Field(field) = &self.nodes[index].content else {
            return;
        };
        let frame = &self.frames[index];
        let state = self.fields.entry(self.nodes[index].identity).or_default();
        let (block, placeholder) = FieldDisplay::block_of(field, Some(state));
        let caret = match self.text.get(TextLayouter::hash_of(&block), None) {
            Some(buffer) if !placeholder => {
                let local_left = (point.0 - frame.content_rect.left) / frame.scale + state.scroll;

                buffer.hit(local_left, field.style.line_height / 2.0).map_or(field.value.len(), |cursor| cursor.index)
            }
            _ => 0,
        };

        state.caret = caret.min(field.value.len());

        if !extend {
            state.anchor = state.caret;
        }

        state.clamped_to(&field.value);
    }

    fn continue_drag(&mut self, drag: PointerDrag, point: (f32, f32)) {
        match drag {
            PointerDrag::Selecting(key) => {
                if let Some(index) = self.index_of(key) {
                    self.place_caret(index, point, true);
                }
            }
            PointerDrag::Sliding(_) => {}
            PointerDrag::Scrollbar { container, start_top, start_offset } => {
                let Some(index) = self.index_of(container) else {
                    return;
                };
                let extent = self.nodes[index].scroll_extent.unwrap_or(0.0);
                let per_pixel =
                    ScrollbarGeometry::offset_per_pixel(self.frames[index].rect, self.frames[index].scale, extent);
                let offset = (start_offset + (point.1 - start_top) * per_pixel).clamp(0.0, extent);

                self.scroll_offsets.insert(container, offset);
                self.needs_layout = true;
            }
        }
    }

    fn slide_message(&self, index: usize, point: (f32, f32), phase: SlidePhase) -> Option<Message> {
        let handler = self.nodes[index].behavior.on_slide.clone()?;
        let rect = self.frames[index].rect;
        let inset = self.nodes[index].behavior.slide_inset * self.frames[index].scale;
        let travel = rect.width - 2.0 * inset;
        let fraction = if travel > 0.0 { ((point.0 - rect.left - inset) / travel).clamp(0.0, 1.0) } else { 0.0 };

        Some(handler(fraction, phase))
    }

    fn scrollbar_drag(&self, chain: &[usize], point: (f32, f32)) -> Option<PointerDrag> {
        chain.iter().find_map(|&node| {
            let extent = self.nodes[node].scroll_extent.filter(|extent| *extent > 0.5)?;
            let identity = self.nodes[node].identity;
            let offset = self.scroll_offsets.get(&identity).copied().unwrap_or(0.0).clamp(0.0, extent);
            let frame = &self.frames[node];
            let thumb = ScrollbarGeometry::thumb(frame.rect, frame.scale, extent, offset).expanded(2.0);

            thumb.contains(point.0, point.1).then_some(PointerDrag::Scrollbar {
                container: identity,
                start_top: point.1,
                start_offset: offset,
            })
        })
    }
}
