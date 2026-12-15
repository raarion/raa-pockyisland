//! lib entry of the `raa-core` crate: pure, testable domain logic that
//! does not depend on Tauri. `main.rs` (the shell) wires these into the app.

pub mod config;
pub mod diagnostics;
pub mod dock;
pub mod ipc;
pub mod island;
pub mod system;
pub mod widgets;
pub mod windows;

/// Semantic version reported to Diagnostics (kept in sync with Cargo.toml
/// by main.rs via `env!("CARGO_PKG_VERSION")` where available).
pub const APP_VERSION: &str = concat!(env!("CARGO_PKG_VERSION"));
