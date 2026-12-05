use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use reaction_lab_render::glam::DVec2;
use reaction_lab_render::{
    BenchCamera, BenchRenderer, BenchScene, DoubleClickTracker, FixedStep, FrameOutcome, GpuContext, Look, MouseButton,
    QualityGovernor, SceneSurface, wgpu,
};
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseScrollDelta, Touch, TouchPhase};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::ModifiersState;
use winit::window::{Theme, Window};

use crate::frame_clock::FrameClock;
use crate::frame_stats::FrameStats;

pub struct LabWindow {
    window: Arc<Window>,
    gpu: GpuContext,
    scene_surface: SceneSurface,
    bench_renderer: BenchRenderer,
    bench_camera: BenchCamera,
    bench_scene: BenchScene,
    double_clicks: DoubleClickTracker,
    opened_at: Instant,
    frame_clock: FrameClock,
    fixed_step: FixedStep,
    quality_governor: QualityGovernor,
    frame_stats: Option<FrameStats>,
    refresh_interval: Option<Duration>,
    look: Look,
    modifiers: ModifiersState,
    cursor: Option<DVec2>,
    needs_present: bool,
    presented_last_frame: bool,
}

impl LabWindow {
    const SCROLL_PIXELS_PER_NOTCH: f64 = 100.0;
    const SLOWEST_REFRESH_MILLIHERTZ: u32 = 10_000;
    const LARGEST_PIXEL_RATIO: f64 = 2.0;

    pub fn open(event_loop: &ActiveEventLoop) -> Result<Self, Box<dyn Error>> {
        let attributes = Window::default_attributes()
            .with_title("ReactionLab")
            .with_inner_size(LogicalSize::new(1280.0, 800.0))
            .with_visible(false);
        let window = Arc::new(event_loop.create_window(attributes)?);
        let display = Box::new(event_loop.owned_display_handle());
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle_from_env(display));
        let surface = instance.create_surface(Arc::clone(&window))?;
        let gpu = pollster::block_on(GpuContext::new(instance, Some(&surface)))?;
        let size = window.inner_size();
        let scene_surface = SceneSurface::new(surface, &gpu, size.width, size.height)?;
        let (width, height) = scene_surface.size();
        let quality_governor = QualityGovernor::default();
        let frame_stats = FrameStats::from_arguments();
        let level = quality_governor.level();
        let resolution_scale = Self::resolution_scale(&window, level.resolution_scale);
        let mut bench_renderer =
            BenchRenderer::new(&gpu, width, height, resolution_scale, level.tier, scene_surface.format());
        let viewport = PhysicalSize::new(width, height).to_logical::<f64>(window.scale_factor());
        let bench_camera = BenchCamera::new(viewport.width, viewport.height);

        if frame_stats.is_some() {
            bench_renderer.time_gpu(&gpu);
        }

        let refresh_interval = Self::monitor_refresh_interval(&window);
        let look = Self::look_for(window.theme().unwrap_or(Theme::Light));
        let mut lab_window = Self {
            window,
            gpu,
            scene_surface,
            bench_renderer,
            bench_camera,
            bench_scene: BenchScene::default(),
            double_clicks: DoubleClickTracker::default(),
            opened_at: Instant::now(),
            frame_clock: FrameClock::default(),
            fixed_step: FixedStep::default(),
            quality_governor,
            frame_stats,
            refresh_interval,
            look,
            modifiers: ModifiersState::empty(),
            cursor: None,
            needs_present: true,
            presented_last_frame: false,
        };

        lab_window.bench_scene.set_effects_quality(&level);
        lab_window.draw()?;
        lab_window.show_maximized();

        Ok(lab_window)
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        self.presented_last_frame = false;

        if size.width == 0 || size.height == 0 {
            self.frame_clock = FrameClock::default();
            return;
        }

        self.scene_surface.resize(&self.gpu, size.width, size.height);
        self.fit_renderer_to_surface();
        self.fit_camera_to_surface();
        self.request_frame();
    }

    pub fn change_scale_factor(&mut self) {
        self.refresh_interval = Self::monitor_refresh_interval(&self.window);
        self.fit_renderer_to_surface();
        self.fit_camera_to_surface();
        self.request_frame();
    }

    pub fn move_window(&mut self) {
        self.refresh_interval = Self::monitor_refresh_interval(&self.window);
    }

    pub fn change_theme(&mut self, theme: Theme) {
        self.look = Self::look_for(theme);
        self.request_frame();
    }

    pub fn change_modifiers(&mut self, modifiers: ModifiersState) {
        self.modifiers = modifiers;
    }

    pub fn change_button(&mut self, state: ElementState, button: winit::event::MouseButton) {
        let (Some(cursor), Some(button)) = (self.cursor, Self::camera_button(button)) else {
            return;
        };

        match state {
            ElementState::Pressed => self.bench_camera.press(button, cursor),
            ElementState::Released => self.bench_camera.release(button, cursor),
        }

        if button == MouseButton::Left {
            self.count_click(state, cursor);
        }

        self.window.request_redraw();
    }

    pub fn move_cursor(&mut self, position: PhysicalPosition<f64>) {
        let cursor = self.logical(position);

        self.cursor = Some(cursor);
        self.bench_camera.move_cursor(cursor);
        self.double_clicks.move_pointer(cursor);

        if self.bench_camera.is_dragging() {
            self.window.request_redraw();
        }
    }

    pub fn scroll(&mut self, wheel_movement: MouseScrollDelta) {
        let Some(cursor) = self.cursor else {
            return;
        };
        let scroll_pixels = match wheel_movement {
            _ if self.modifiers.shift_key() => 0.0,
            MouseScrollDelta::LineDelta(_, notches) => -f64::from(notches) * Self::SCROLL_PIXELS_PER_NOTCH,
            MouseScrollDelta::PixelDelta(pixels) => -pixels.to_logical::<f64>(self.window.scale_factor()).y,
        };

        self.bench_camera.scroll(scroll_pixels, self.modifiers.control_key(), cursor);
        self.window.request_redraw();
    }

    pub fn touch(&mut self, touch: Touch) {
        let location = self.logical(touch.location);

        match touch.phase {
            TouchPhase::Started => self.bench_camera.touch_down(touch.id, location),
            TouchPhase::Moved => self.bench_camera.touch_move(touch.id, location),
            TouchPhase::Ended | TouchPhase::Cancelled => self.bench_camera.touch_up(touch.id),
        }

        self.window.request_redraw();
    }

    pub fn cancel_gestures(&mut self) {
        self.bench_camera.cancel();
        self.double_clicks = DoubleClickTracker::default();
    }

    pub fn request_frame(&mut self) {
        self.needs_present = true;
        self.window.request_redraw();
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

        let update =
            self.bench_scene.update(delta_seconds, self.fixed_step.remainder_seconds(), &mut self.bench_camera);
        let glow_arrived = self.bench_renderer.run_effects(&self.gpu, &mut self.bench_scene);
        let mut presented = false;

        if update.present || glow_arrived || self.needs_present {
            self.needs_present = false;
            presented = self.present(size)?;
        }

        if presented {
            self.govern(delta_seconds, now);
        }

        self.presented_last_frame = presented && (update.present || update.animating);

        if update.present || update.animating || glow_arrived || self.bench_renderer.awaiting_effects() {
            self.window.request_redraw();
        } else {
            self.frame_clock.rest();
        }

        Ok(())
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

    fn present(&mut self, size: PhysicalSize<u32>) -> Result<bool, Box<dyn Error>> {
        let outcome = self.bench_renderer.draw(
            &self.gpu,
            &self.scene_surface,
            &self.look,
            &self.bench_camera,
            &self.bench_scene,
            || {
                self.window.pre_present_notify();
            },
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

    fn count_click(&mut self, state: ElementState, cursor: DVec2) {
        match state {
            ElementState::Pressed => self.double_clicks.press(cursor, self.opened_at.elapsed().as_secs_f64()),
            ElementState::Released if self.double_clicks.release() => self.fit_or_focus(cursor),
            ElementState::Released => {}
        }
    }

    fn fit_or_focus(&mut self, cursor: DVec2) {
        match self.bench_scene.pick(&self.bench_camera, cursor).map(|unit| unit.id.clone()) {
            Some(unit_id) => {
                self.bench_scene.focus_unit(&unit_id, &mut self.bench_camera, true);
            }
            None => self.bench_scene.frame(&mut self.bench_camera, true),
        }
    }

    fn fit_renderer_to_surface(&mut self) {
        let (width, height) = self.scene_surface.size();
        let level = self.quality_governor.level();
        let resolution_scale = Self::resolution_scale(&self.window, level.resolution_scale);

        self.bench_renderer.fit(&self.gpu, width, height, resolution_scale, level.tier);
    }

    fn resolution_scale(window: &Window, level_scale: f64) -> f64 {
        (Self::LARGEST_PIXEL_RATIO / window.scale_factor()).min(1.0) * level_scale
    }

    fn fit_camera_to_surface(&mut self) {
        let (width, height) = self.scene_surface.size();
        let viewport = PhysicalSize::new(width, height).to_logical::<f64>(self.window.scale_factor());

        self.bench_camera.resize(viewport.width, viewport.height);
    }

    fn logical(&self, position: PhysicalPosition<f64>) -> DVec2 {
        let position = position.to_logical::<f64>(self.window.scale_factor());

        DVec2::new(position.x, position.y)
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

    fn look_for(theme: Theme) -> Look {
        match theme {
            Theme::Light => Look::light(),
            Theme::Dark => Look::dark(),
        }
    }

    fn show_maximized(&self) {
        self.window.set_maximized(true);
        self.window.set_visible(true);
        self.window.set_maximized(true);
        self.window.request_redraw();
    }
}
