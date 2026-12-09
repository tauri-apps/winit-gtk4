<!--
Copyright 2026 Tauri Programme within The Commons Conservancy
SPDX-License-Identifier: Apache-2.0
SPDX-License-Identifier: MIT
-->

# winit-gtk4

A GTK4 backend for [winit](https://github.com/rust-windowing/winit), with Wayland
and X11 support through GTK/GDK.

Requires Linux, GTK 4.14+ development libraries, and Rust 1.92+.
On Ubuntu, install GTK with `sudo apt-get install libgtk-4-dev`.

## Usage

```toml
[dependencies]
winit = { version = "=0.31.0-beta.5", default-features = false }
winit-gtk4 = "0.1"
```

Create the backend on the main thread and pass it to winit:

```rust
let backend = winit_gtk4::EventLoop::new(&Default::default())?;
let event_loop = winit::event_loop::EventLoop::from_backend(Box::new(backend));
```

Run the [example](examples/window.rs) with `cargo run --example window`.
Set `GDK_BACKEND=x11` or `GDK_BACKEND=wayland` to select a display backend.

## License

Apache-2.0/MIT
