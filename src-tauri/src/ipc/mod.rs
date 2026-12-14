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

#[cfg(test)]
mod tests {
    use super::commands;
    use super::*;

    #[test]
    fn settings_is_the_only_config_writer() {
        for label in ["island", "dock", "panel", "diagnostics", "widget", "whatever"] {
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
            assert!(allowed_caller(label, commands::CONFIG_GET), "{label} boleh baca");
        }
    }

    #[test]
    fn widgets_have_no_builtin_commands() {
        // Phase 2: widget permissions come from widget.json manifest only.
        for cmd in [commands::DIAGNOSTICS_SNAPSHOT, commands::CONFIG_GET, commands::CONFIG_SAVE] {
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
}
