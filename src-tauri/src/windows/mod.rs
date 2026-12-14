//! Central window management (charter §10.4). Phase 1 establishes the
//! **labels, roles and positioning contract**; the actual Tauri window
//! creation lives in `main.rs` (it needs the app handle).
//!
//! Everything is computed from the **primary monitor geometry** (D-07) and
//! scaled by the HiDPI factor (D-08 / W-04).

use serde::Serialize;

use crate::system::MonitorGeometry;

/// Every window Raa-PockyIsland creates, ever. One place, so ACLs and
/// window-creation code cannot drift apart (§10.4, D-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum WindowRole {
    /// PoKo dynamic island, top-center (D-10 states arrive Phase 3).
    Island,
    /// Raa-Dock, bottom-center (pinned apps Phase 4).
    Dock,
    /// Hidden panel/launcher (Phase 7).
    Panel,
    /// Settings GUI — the only role allowed to write config (B.3).
    Settings,
    /// One per active widget (Phase 2).
    Widget,
    /// Diagnostics page.
    Diagnostics,
}

impl WindowRole {
    /// The Tauri window label — a stable string, used by capabilities.
    pub fn label(self) -> &'static str {
        match self {
            WindowRole::Island => "island",
            WindowRole::Dock => "dock",
            WindowRole::Panel => "panel",
            WindowRole::Settings => "settings",
            WindowRole::Widget => "widget",
            WindowRole::Diagnostics => "diagnostics",
        }
    }
}

/// Where a role sits on the primary monitor (screen fractions, not pixels:
/// HiDPI scaling happens at creation time).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct AnchoredSize {
    pub width_frac: f64,
    pub height_frac: f64,
}

impl WindowRole {
    /// Fractional size of the role's window on the primary monitor.
    /// Layout must remain readable at 1366x768 (D-13 — the reference floor).
    pub fn default_size(self) -> AnchoredSize {
        match self {
            WindowRole::Island => AnchoredSize {
                width_frac: 0.30,
                height_frac: 0.09,
            },
            WindowRole::Dock => AnchoredSize {
                width_frac: 0.50,
                height_frac: 0.10,
            },
            WindowRole::Panel => AnchoredSize {
                width_frac: 0.42,
                height_frac: 0.46,
            },
            WindowRole::Settings => AnchoredSize {
                width_frac: 0.46,
                height_frac: 0.52,
            },
            WindowRole::Widget => AnchoredSize {
                width_frac: 0.20,
                height_frac: 0.16,
            },
            WindowRole::Diagnostics => AnchoredSize {
                width_frac: 0.52,
                height_frac: 0.62,
            },
        }
    }
}

/// Computes the pixel rect of a window role on the primary monitor,
/// applying the HiDPI scale — the single place pixel math lives (§10.4.5).
/// Returned as (x, y, width, height) physical pixels, top-left origin.
pub fn place_role(role: WindowRole, monitor: &MonitorGeometry) -> (i32, i32, u32, u32) {
    let size = role.default_size();
    // HiDPI: fractional sizes are scale-invariant; keep pixels honest.
    let width = (monitor.width as f64 * size.width_frac).round() as u32;
    let height = (monitor.height as f64 * size.height_frac).round() as u32;
    let cx = monitor.x + monitor.width as i32 / 2;
    match role {
        WindowRole::Island => {
            // top-center
            (cx - width as i32 / 2, monitor.y, width, height)
        }
        WindowRole::Dock => {
            // bottom-center
            (
                cx - width as i32 / 2,
                monitor.y + monitor.height as i32 - height as i32,
                width,
                height,
            )
        }
        WindowRole::Widget => {
            // default origin (top-left) — real slots come from config
            (monitor.x, monitor.y, width, height)
        }
        _ => {
            // centered window
            (
                cx - width as i32 / 2,
                monitor.y + monitor.height as i32 / 2 - height as i32 / 2,
                width,
                height,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor_1366x768() -> MonitorGeometry {
        MonitorGeometry {
            width: 1366,
            height: 768,
            x: 0,
            y: 0,
            scale: 1.0,
        }
    }

    #[test]
    fn labels_are_stable_and_kebab() {
        for role in [
            WindowRole::Island,
            WindowRole::Dock,
            WindowRole::Panel,
            WindowRole::Settings,
            WindowRole::Widget,
            WindowRole::Diagnostics,
        ] {
            let label = role.label();
            assert!(!label.is_empty());
            assert!(label.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
        }
    }

    #[test]
    fn island_is_top_center_of_primary() {
        let m = monitor_1366x768();
        let (x, y, w, _h) = place_role(WindowRole::Island, &m);
        assert_eq!(y, 0, "island menempel tepi atas");
        let center_gap = (x as f64 * 2.0 + f64::from(w)) - f64::from(m.width);
        assert!(
            center_gap.abs() <= 1.0,
            "island harus terpusat, selisih {center_gap}"
        );
        assert!(w >= 360, "lebar island ({w}) terbaca di 1366 (D-13)");
    }

    #[test]
    fn dock_is_bottom_center_of_primary() {
        let m = monitor_1366x768();
        let (x, y, w, h) = place_role(WindowRole::Dock, &m);
        assert_eq!(y + h as i32, m.height as i32, "dock menempel tepi bawah");
        let center_gap = (x as f64 * 2.0 + f64::from(w)) - f64::from(m.width);
        assert!(
            center_gap.abs() <= 1.0,
            "dock harus terpusat, selisih {center_gap}"
        );
    }

    #[test]
    fn centered_roles_are_centered() {
        let m = monitor_1366x768();
        let (x, y, w, h) = place_role(WindowRole::Settings, &m);
        assert_eq!(
            (x + w as i32 / 2, y + h as i32 / 2),
            (m.width as i32 / 2, m.height as i32 / 2)
        );
    }

    #[test]
    fn placement_respects_monitor_offset() {
        // A monitor positioned at x=1920 must not place windows at 0.
        let m = MonitorGeometry {
            width: 1366,
            height: 768,
            x: 1920,
            y: 1080,
            scale: 1.0,
        };
        let (x, y, _, _) = place_role(WindowRole::Island, &m);
        assert!(
            x >= 1920,
            "island harus berada di dalam monitor primer, bukan 0"
        );
        assert!(y >= 1080);
    }

    #[test]
    fn layout_fits_reference_resolution() {
        // D-13: 1366x768 is the floor. Island + Dock must not eat the work
        // area: combined height stays under a third of the screen.
        let m = monitor_1366x768();
        let (_x, _y, _w, ih) = place_role(WindowRole::Island, &m);
        let (_x2, _y2, _w2, dh) = place_role(WindowRole::Dock, &m);
        let combined = f64::from(ih + dh) / f64::from(m.height);
        assert!(combined < 0.34, "island+dock terlalu tinggi: {combined}");
    }
}
