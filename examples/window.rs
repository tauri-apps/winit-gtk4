// Copyright 2026 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

//! Run with GDK_BACKEND=x11 or GDK_BACKEND=wayland to select GTK's display backend.
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};
use winit_gtk4::{EventLoop as GtkEventLoop, EventLoopAttributes};

#[derive(Default)]
struct Application {
    window: Option<Box<dyn Window>>,
}

impl ApplicationHandler for Application {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.window = Some(
            event_loop
                .create_window(
                    WindowAttributes::default().with_title("winit-gtk4 external backend"),
                )
                .expect("create GTK4 window"),
        );
    }

    fn window_event(
        &mut self,
        event_loop: &dyn ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if matches!(event, WindowEvent::CloseRequested) {
            self.window = None;
            event_loop.exit();
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = GtkEventLoop::new(&EventLoopAttributes {
        application_id: Some("org.tauri.WinitGtk4Example".into()),
    })?;
    let event_loop = EventLoop::from_backend(Box::new(backend));
    event_loop.run_app(Box::new(Application::default()))?;
    Ok(())
}
