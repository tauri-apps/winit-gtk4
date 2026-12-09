// Copyright 2026 Tauri Programme within The Commons Conservancy
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

//! A GTK4 external backend for winit.
//!
//! Create an [`EventLoop`] on the GTK main thread and pass it to
//! `winit::event_loop::EventLoop::from_backend`. GTK/GDK selects Wayland or X11
//! at runtime.
//!
//! ```no_run
//! use winit_gtk4::{EventLoop, EventLoopAttributes};
//!
//! let backend = EventLoop::new(&EventLoopAttributes::default())?;
//! let event_loop = winit::event_loop::EventLoop::from_backend(Box::new(backend));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use winit_core::event_loop::ActiveEventLoop as CoreActiveEventLoop;
use winit_core::window::{PlatformWindowAttributes, Window as CoreWindow};

pub use self::event_loop::{ActiveEventLoop, EventLoop, EventLoopAttributes};
pub use self::window::Window;

macro_rules! os_error {
    ($error:expr $(,)?) => {{ winit_core::error::OsError::new(line!(), file!(), $error) }};
}

mod cursor;
mod dnd;
mod event_loop;
mod icon;
mod keysym;
mod monitor;
mod sink;
mod wayland;
mod window;
mod x11;

/// Additional methods on [`ActiveEventLoop`] that are specific to GTK4.
pub trait ActiveEventLoopExtGtk4 {
    /// True if the [`ActiveEventLoop`] uses GTK4.
    fn is_gtk4(&self) -> bool;
}

impl ActiveEventLoopExtGtk4 for dyn CoreActiveEventLoop + '_ {
    #[inline]
    fn is_gtk4(&self) -> bool {
        self.cast_ref::<ActiveEventLoop>().is_some()
    }
}

/// Additional methods on [`Window`] that are specific to GTK4.
///
/// [`Window`]: winit_core::window::Window
pub trait WindowExtGtk4 {
    /// Returns the underlying GTK application window.
    ///
    /// GTK objects must be used according to GTK's thread and main-context rules.
    fn gtk_window(&self) -> Option<gtk4::ApplicationWindow>;
}

impl WindowExtGtk4 for dyn CoreWindow + '_ {
    #[inline]
    fn gtk_window(&self) -> Option<gtk4::ApplicationWindow> {
        Some(self.cast_ref::<Window>()?.gtk_window())
    }
}

/// Window attributes specific to GTK4.
///
/// GTK application identity is configured on
/// [`EventLoopAttributes::application_id`] because it is a process/application property,
/// not a per-window setting.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct WindowAttributesGtk4 {}

impl PlatformWindowAttributes for WindowAttributesGtk4 {
    fn box_clone(&self) -> Box<dyn PlatformWindowAttributes> {
        Box::new(self.clone())
    }
}
