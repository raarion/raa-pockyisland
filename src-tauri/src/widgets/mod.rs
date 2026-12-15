//! Widget engine domain (charter §9.5, §10.6–10.7, Fase 2′). Pure,
//! Tauri-free logic; the app shell wires it into windows and IPC.
//!
//! - [`manifest`] — `widget.json` schema + validation (D-05).
//! - [`scanner`]  — folder scan: valid manifests in, rejections logged.
//! - [`registry`] — config slots + auto-slot ("tambah folder = tampil"),
//!   merged per-widget config, default positioning.
//! - [`lifecycle`] — per-widget status tracking + error isolation (§10.7).
//! - [`csp`]      — per-widget Content-Security-Policy (D-04).
//! - [`theme`]    — theme folder registry + `theme://` path resolution.
//! - [`watcher`]  — klasifikasi perubahan file → hot reload (§9.5).

pub mod csp;
pub mod lifecycle;
pub mod manifest;
pub mod registry;
pub mod scanner;
pub mod theme;
pub mod watcher;

pub use manifest::{ManifestError, WidgetManifest};
pub use registry::{ResolvedWidget, SlotResolution};
pub use scanner::ScanReport;
