//! IPC command allowlist (charter §10.5, D-04). Phase 1 defines the
//! **namespace contract**; implementations grow with each phase.

/// Command names exposed to the frontend. The list is the single source of
/// truth mirrored in `capabilities/*.json` — those files grant exactly
/// these identifiers to exactly the windows that need them.
pub mod commands {
    /// Read-only environment facts (used by Diagnostics).
    pub const DIAGNOSTICS_SNAPSHOT: &str = "diagnostics_snapshot";
    /// Read current config (all windows may read; only Settings may write).
    pub const CONFIG_GET: &str = "config_get";
    /// Write config (Settings only — B.3).
    pub const CONFIG_SAVE: &str = "config_save";
}

/// Commands callable from **widget windows**, gated by the widget's own
/// `widget.json` permissions (charter §10.6, D-04 — deny-by-default:
/// widget tanpa izin yang sesuai tidak bisa memanggil command apa pun).
pub mod widget_commands {
    /// CPU/RAM snapshot — izin `system:read` (widget System Monitor).
    pub const SYSTEM_STATS: &str = "widget_system_stats";
    /// MPRIS read-only — izin `mpris:read` (widget Music Controller).
    pub const MPRIS_STATE: &str = "widget_mpris_state";
}

/// Which windows may call which commands (charter B.3 illustration).
/// Unit tests enforce that the pairs stay deny-by-default.
pub fn allowed_caller(window_label: &str, command: &str) -> bool {
    match (window_label, command) {
        // Diagnostics page reads its own snapshot.
        ("diagnostics", commands::DIAGNOSTICS_SNAPSHOT) => true,
        // Any built-in window may read config for rendering purposes.
        (label, commands::CONFIG_GET) if BUILTIN_READERS.contains(&label) => true,
        // Settings is the ONLY writer.
        ("settings", commands::CONFIG_SAVE) => true,
        _ => false,
    }
}

const BUILTIN_READERS: &[&str] = &[
    "island",
    "dock",
    "panel",
    "settings",
    "diagnostics",
    // widget windows are NOT in this list: Phase 2 grants per-manifest.
];

/// Label jendela widget berbentuk `widget-<id>`. Mengembalikan id widget.
pub fn widget_id_from_label(label: &str) -> Option<&str> {
    label.strip_prefix("widget-").filter(|id| !id.is_empty())
}

/// Apakah command builtin boleh dipanggil jendela ini? Dijalankan di setiap
/// handler command (lapis kedua di belakang capabilities — D-04).
pub fn check_caller(window_label: &str, command: &str) -> Result<(), String> {
    if allowed_caller(window_label, command) {
        Ok(())
    } else {
        tracing::warn!(
            "command '{command}' ditolak dari jendela '{window_label}' — pelanggaran ACL dicatat"
        );
        Err(format!(
            "jendela '{window_label}' tidak berizin memanggil '{command}'"
        ))
    }
}

/// Izin command widget: command hanya boleh bila manifest widget yang
/// memanggil memiliki izin yang dipetakan ke command itu. `network` bukan
/// command — ia diwujudkan lewat CSP per-widget (widgets::csp).
pub fn widget_permits(permissions: &[String], command: &str) -> bool {
    let has = |p: &str| permissions.iter().any(|x| x == p);
    match command {
        widget_commands::SYSTEM_STATS => has("system:read"),
        widget_commands::MPRIS_STATE => has("mpris:read"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::commands;
    use super::*;

    #[test]
    fn settings_is_the_only_config_writer() {
        for label in [
            "island",
            "dock",
            "panel",
            "diagnostics",
            "widget",
            "whatever",
        ] {
            assert!(
                !allowed_caller(label, commands::CONFIG_SAVE),
                "'{label}' tidak boleh menulis config"
            );
        }
        assert!(allowed_caller("settings", commands::CONFIG_SAVE));
    }

    #[test]
    fn builtin_windows_may_read_config() {
        for label in BUILTIN_READERS {
            assert!(
                allowed_caller(label, commands::CONFIG_GET),
                "{label} boleh baca"
            );
        }
    }

    #[test]
    fn widgets_have_no_builtin_commands() {
        // Phase 2: widget permissions come from widget.json manifest only.
        for cmd in [
            commands::DIAGNOSTICS_SNAPSHOT,
            commands::CONFIG_GET,
            commands::CONFIG_SAVE,
        ] {
            assert!(
                !allowed_caller("widget", cmd),
                "jendela widget tidak boleh command builtin {cmd}"
            );
        }
    }

    #[test]
    fn unknown_commands_are_denied_everywhere() {
        for label in BUILTIN_READERS {
            assert!(!allowed_caller(label, "secret:everything"));
        }
    }

    #[test]
    fn widget_labels_parse_to_ids() {
        assert_eq!(
            widget_id_from_label("widget-jam-analog"),
            Some("jam-analog")
        );
        assert_eq!(widget_id_from_label("widget-cuaca2"), Some("cuaca2"));
        assert_eq!(widget_id_from_label("widget-"), None);
        assert_eq!(widget_id_from_label("island"), None);
        assert_eq!(widget_id_from_label("widget"), None);
    }

    #[test]
    fn widget_commands_follow_manifest_permissions() {
        use super::widget_commands;
        // Tanpa izin: semua command widget ditolak (deny-by-default).
        assert!(!widget_permits(&[], widget_commands::SYSTEM_STATS));
        assert!(!widget_permits(&[], widget_commands::MPRIS_STATE));
        // system:read → hanya stats.
        let sys = vec!["system:read".to_string()];
        assert!(widget_permits(&sys, widget_commands::SYSTEM_STATS));
        assert!(!widget_permits(&sys, widget_commands::MPRIS_STATE));
        // mpris:read → hanya mpris.
        let mpris = vec!["mpris:read".to_string()];
        assert!(widget_permits(&mpris, widget_commands::MPRIS_STATE));
        assert!(!widget_permits(&mpris, widget_commands::SYSTEM_STATS));
        // network tidak membuka command apa pun.
        let net = vec!["network".to_string()];
        assert!(!widget_permits(&net, widget_commands::SYSTEM_STATS));
        assert!(!widget_permits(&net, widget_commands::MPRIS_STATE));
    }

    #[test]
    fn unknown_widget_command_is_denied_even_with_all_permissions() {
        let all = vec![
            "network".to_string(),
            "mpris:read".to_string(),
            "system:read".to_string(),
        ];
        assert!(!widget_permits(&all, "config_save"));
        assert!(!widget_permits(&all, "secret:everything"));
        assert!(!widget_permits(&all, "config_get"));
    }

    #[test]
    fn check_caller_reports_denials_without_panicking() {
        assert!(check_caller("settings", commands::CONFIG_SAVE).is_ok());
        assert!(check_caller("island", commands::CONFIG_SAVE).is_err());
        let err = check_caller("widget-jam-analog", commands::CONFIG_GET).unwrap_err();
        assert!(err.contains("tidak berizin"));
    }
}
