use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use reaction_lab_render::glam::DVec2;
use reaction_lab_render::{
    BenchCamera, BenchRenderer, FrameOutcome, GpuContext, Look, MouseButton, SceneSurface, wgpu,
};
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseScrollDelta, Touch, TouchPhase};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::ModifiersState;
use winit::window::{Theme, Window};

use crate::frame_clock::FrameClock;

pub struct LabWindow {
    window: Arc<Window>,
    gpu: GpuContext,
    scene_surface: SceneSurface,
    bench_renderer: BenchRenderer,
    bench_camera: BenchCamera,
    frame_clock: FrameClock,
    refresh_interval: Option<Duration>,
    look: Look,
    modifiers: ModifiersState,
    cursor: Option<DVec2>,
    needs_present: bool,
}

impl LabWindow {
    const SCROLL_PIXELS_PER_NOTCH: f64 = 100.0;
    const SLOWEST_REFRESH_MILLIHERTZ: u32 = 10_000;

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
        let bench_renderer = BenchRenderer::new(&gpu, width, height, scene_surface.format());
        let viewport = PhysicalSize::new(width, height).to_logical::<f64>(window.scale_factor());
        let bench_camera = BenchCamera::new(viewport.width, viewport.height);
        let refresh_interval = Self::monitor_refresh_interval(&window);
        let look = Self::look_for(window.theme().unwrap_or(Theme::Light));
        let mut lab_window = Self {
            window,
            gpu,
            scene_surface,
            bench_renderer,
            bench_camera,
            frame_clock: FrameClock::default(),
            refresh_interval,
            look,
            modifiers: ModifiersState::empty(),
            cursor: None,
            needs_present: true,
        };

        lab_window.draw()?;
        lab_window.show_maximized();

        Ok(lab_window)
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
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

        self.window.request_redraw();
    }

    pub fn move_cursor(&mut self, position: PhysicalPosition<f64>) {
        let cursor = self.logical(position);

        self.cursor = Some(cursor);
        self.bench_camera.move_cursor(cursor);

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

        let delta_seconds = self.frame_clock.tick(Instant::now(), self.refresh_interval);
        let moved = self.bench_camera.update(delta_seconds);

        if moved || self.needs_present {
            self.needs_present = false;
            self.present(size)?;
        }

        if moved {
            self.window.request_redraw();
        } else {
            self.frame_clock.rest();
        }

        Ok(())
    }

    fn present(&mut self, size: PhysicalSize<u32>) -> Result<(), Box<dyn Error>> {
        let outcome = self.bench_renderer.draw(&self.gpu, &self.scene_surface, &self.look, &self.bench_camera, || {
            self.window.pre_present_notify();
        });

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

        Ok(())
    }

    fn fit_renderer_to_surface(&mut self) {
        let (width, height) = self.scene_surface.size();

        self.bench_renderer.resize(&self.gpu, width, height);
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
