//! WindowProvider — abstraction over the display server (charter D-03).
//!
//! v1 ships the X11 implementation only; the trait exists so the Wayland
//! path (Phase 10) can be added without touching consumers. Everything here
//! is **read-only**: detection, never mutation.
//!
//! Fase 2′ menambah `stats` (System Monitor) dan `mpris` (Music) — sumber
//! data widget bawaan di balik izin `system:read` / `mpris:read`.

pub mod mpris;
pub mod stats;

pub use stats::SystemStats;

use std::fmt;

use serde::Serialize;

/// Geometry of the primary monitor (D-07: v1 positions everything from it).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MonitorGeometry {
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    /// HiDPI scale factor from `Xft.dpi` (W-04: untested in the field).
    pub scale: f64,
}

/// Environment facts collected at startup — feeds Diagnostics (§10.10) and
/// the compositor/solid-mode decision (D-08).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EnvironmentSnapshot {
    pub session_type: String,
    pub display: String,
    pub compositor: CompositorState,
    pub primary_monitor: Option<MonitorGeometry>,
}

/// What Phase 0 proved we must treat as a first-class state, not a crash.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CompositorState {
    /// `_NET_WM_CM_S0` is owned — transparency works.
    Active { owner_window: u32 },
    /// No owner: **solid-mode fallback is mandatory** (D-08).
    Absent,
    /// Could not even reach the display.
    Unknown,
}

impl fmt::Display for CompositorState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompositorState::Active { owner_window } => {
                write!(f, "aktif (owner 0x{owner_window:x})")
            }
            CompositorState::Absent => write!(f, "mati — mode solid wajib"),
            CompositorState::Unknown => write!(f, "tidak diketahui"),
        }
    }
}

/// The read-only surface the shell needs from the display server today.
pub trait WindowProvider: Send + Sync {
    /// Compositor detection via the `_NET_WM_CM_S0` selection owner.
    fn compositor_state(&self) -> CompositorState;
    /// Primary monitor geometry incl. HiDPI scale (RandR + `Xft.dpi`).
    fn primary_monitor(&self) -> Option<MonitorGeometry>;
    /// Everything at once, for Diagnostics.
    fn snapshot(&self) -> EnvironmentSnapshot;
}

// ---------------------------------------------------------------------------
// X11 implementation (v1 — see D-03; Wayland arrives in Phase 10)
// ---------------------------------------------------------------------------

pub mod x11 {
    use super::*;

    use std::env;

    use x11rb::connection::Connection;
    use x11rb::protocol::randr::ConnectionExt as RandrExt;
    use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt as XprotoExt};
    use x11rb::rust_connection::RustConnection;

    /// Concrete [`WindowProvider`] over X11/RandR/EWMH.
    pub struct X11WindowProvider {
        conn: std::sync::Mutex<Option<RustConnection>>,
        screen_num: usize,
    }

    impl X11WindowProvider {
        /// Connects to `$DISPLAY`. Fails only when there is no X session —
        /// the caller decides how fatal that is.
        pub fn connect() -> Result<Self, String> {
            let (conn, screen_num) =
                x11rb::connect(None).map_err(|e| format!("X11 connect: {e}"))?;
            Ok(Self {
                conn: std::sync::Mutex::new(Some(conn)),
                screen_num,
            })
        }

        /// Runs `f` with the live connection, reconnecting once if it was
        /// lost. Returns `None` when X11 is unreachable — callers map that
        /// to their "unknown" state; nothing here may panic.
        fn with_conn<T>(&self, f: impl FnOnce(&RustConnection, usize) -> T) -> Option<T> {
            let mut guard = self.conn.lock().expect("x11 conn lock");
            if guard.is_none() {
                *guard = x11rb::connect(None).ok().map(|(c, _)| c);
            }
            guard.as_ref().map(|conn| f(conn, self.screen_num))
        }
    }

    fn intern(conn: &RustConnection, name: &str) -> Option<Atom> {
        conn.intern_atom(false, name.as_bytes())
            .ok()?
            .reply()
            .ok()
            .map(|r| r.atom)
    }

    fn get_string_property(conn: &RustConnection, win: Atom, prop: Atom) -> Option<String> {
        let reply = conn
            .get_property(false, win, prop, AtomEnum::ANY, 0, 4096)
            .ok()?
            .reply()
            .ok()?;
        Some(String::from_utf8_lossy(&reply.value).to_string())
    }

    /// Parses `Xft.dpi` out of a RESOURCE_MANAGER string (same parser contract
    /// the Phase 0 spike used; kept pure for unit tests).
    pub fn parse_xft_dpi(raw: &str) -> Option<u32> {
        raw.lines()
            .find(|l| l.trim_start().starts_with("Xft.dpi:"))
            .and_then(|l| l.split(':').nth(1))
            .and_then(|v| v.trim().split('.').next()?.parse::<u32>().ok())
    }

    /// Rounds a DPI to the nearest quarter-step scale factor.
    pub fn dpi_to_scale(dpi: u32) -> f64 {
        (dpi as f64 / 96.0 * 4.0).round() / 4.0
    }

    impl WindowProvider for X11WindowProvider {
        fn compositor_state(&self) -> CompositorState {
            self.with_conn(|conn, _| {
                let cm_atom = match intern(conn, "_NET_WM_CM_S0") {
                    Some(a) => a,
                    None => return CompositorState::Unknown,
                };
                match conn.get_selection_owner(cm_atom) {
                    Ok(c) => match c.reply() {
                        Ok(r) if r.owner != x11rb::NONE => CompositorState::Active {
                            owner_window: r.owner,
                        },
                        _ => CompositorState::Absent,
                    },
                    Err(_) => CompositorState::Unknown,
                }
            })
            .unwrap_or(CompositorState::Unknown)
        }

        fn primary_monitor(&self) -> Option<MonitorGeometry> {
            self.with_conn(|conn, screen_num| {
                let setup = conn.setup();
                let screen = setup.roots.get(screen_num)?;
                let root = screen.root;

                let (w, h, x, y) = match conn
                    .randr_get_monitors(root, true)
                    .ok()
                    .and_then(|c| c.reply().ok())
                {
                    Some(rep) if !rep.monitors.is_empty() => {
                        let m = rep
                            .monitors
                            .iter()
                            .find(|m| m.primary)
                            .or_else(|| rep.monitors.first())?;
                        (
                            u32::from(m.width),
                            u32::from(m.height),
                            i32::from(m.x),
                            i32::from(m.y),
                        )
                    }
                    _ => (
                        u32::from(screen.width_in_pixels),
                        u32::from(screen.height_in_pixels),
                        0,
                        0,
                    ),
                };

                let dpi = intern(conn, "RESOURCE_MANAGER")
                    .and_then(|rm| get_string_property(conn, root, rm))
                    .and_then(|raw| parse_xft_dpi(&raw))
                    .unwrap_or(96);
                let scale = dpi_to_scale(dpi);

                Some(MonitorGeometry {
                    width: w,
                    height: h,
                    x,
                    y,
                    scale,
                })
            })
            .flatten()
        }

        fn snapshot(&self) -> EnvironmentSnapshot {
            let session_type = env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unset".into());
            let display = env::var("DISPLAY").unwrap_or_else(|_| "unset".into());
            EnvironmentSnapshot {
                session_type,
                display,
                compositor: self.compositor_state(),
                primary_monitor: self.primary_monitor(),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Tests — pure logic only (no X server in CI).
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::x11::{dpi_to_scale, parse_xft_dpi};
    use super::*;

    #[test]
    fn xft_dpi_parses_common_forms() {
        assert_eq!(parse_xft_dpi("Xft.dpi:\t96\nXft.antialias: 1"), Some(96));
        assert_eq!(parse_xft_dpi("Xft.dpi:192"), Some(192));
        assert_eq!(parse_xft_dpi("Xft.dpi: 144.0"), Some(144));
        assert_eq!(parse_xft_dpi("Xcursor.size: 24"), None);
        assert_eq!(parse_xft_dpi(""), None);
    }

    #[test]
    fn scale_factor_rounds_to_quarter_steps() {
        assert_eq!(dpi_to_scale(96), 1.0);
        assert_eq!(dpi_to_scale(144), 1.5);
        assert_eq!(dpi_to_scale(192), 2.0);
        assert_eq!(dpi_to_scale(168), 1.75);
        assert_eq!(dpi_to_scale(100), 1.0);
    }

    #[test]
    fn compositor_state_display_is_actionable() {
        let s = CompositorState::Absent;
        assert!(
            s.to_string().contains("solid"),
            "pesan harus menyebut mode solid"
        );
    }
}
