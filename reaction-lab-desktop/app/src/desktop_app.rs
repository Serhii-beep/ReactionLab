use std::error::Error;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoopProxy};
use winit::window::WindowId;

use crate::app_event::AppEvent;
use crate::lab_window::LabWindow;

pub struct DesktopApp {
    proxy: EventLoopProxy<AppEvent>,
    lab_window: Option<LabWindow>,
    fatal_error: Option<Box<dyn Error>>,
}

impl DesktopApp {
    pub fn new(proxy: EventLoopProxy<AppEvent>) -> Self {
        Self { proxy, lab_window: None, fatal_error: None }
    }

    pub fn into_result(self) -> Result<(), Box<dyn Error>> {
        match self.fatal_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    fn stop(&mut self, event_loop: &ActiveEventLoop, error: Box<dyn Error>) {
        self.fatal_error = Some(error);
        event_loop.exit();
    }
}

impl ApplicationHandler<AppEvent> for DesktopApp {
    fn new_events(&mut self, _event_loop: &ActiveEventLoop, cause: StartCause) {
        if let (StartCause::ResumeTimeReached { .. }, Some(lab_window)) = (cause, self.lab_window.as_mut()) {
            lab_window.tick(Instant::now());
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.lab_window.is_some() {
            return;
        }

        match LabWindow::open(event_loop, &self.proxy) {
            Ok(lab_window) => self.lab_window = Some(lab_window),
            Err(error) => self.stop(event_loop, error),
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: AppEvent) {
        if let Some(lab_window) = self.lab_window.as_mut() {
            lab_window.user_event(event);

            if lab_window.quit_requested() {
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: WindowId, event: WindowEvent) {
        let Some(lab_window) = self.lab_window.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                if let Err(error) = lab_window.draw() {
                    self.stop(event_loop, error);
                }
            }
            other => lab_window.window_event(&other),
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let deadline = self.lab_window.as_ref().and_then(LabWindow::next_deadline);

        event_loop.set_control_flow(match deadline {
            Some(deadline) => ControlFlow::WaitUntil(deadline),
            None => ControlFlow::Wait,
        });
    }
}
