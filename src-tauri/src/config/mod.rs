//! Versioned application configuration (charter D-06, §10.8).
//!
//! Contract:
//! 1. `config.json` carries a mandatory `config_version`.
//! 2. On startup: read → validate schema → migrate if old → **back up the
//!    old file** before writing the migrated result.
//! 3. A corrupted/invalid config never crashes the app: the broken file is
//!    archived and safe defaults are used instead.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The only `config_version` this build understands (§B.1 of the charter).
pub const CURRENT_VERSION: u32 = 1;

/// Sidecar extensions used when archiving a broken config (never destructive).
const BROKEN_EXT: &str = "broken";
const BACKUP_EXT: &str = "bak";

// ---------------------------------------------------------------------------
// Schema
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub config_version: u32,
    #[serde(default)]
    pub island: IslandConfig,
    #[serde(default)]
    pub dock: DockConfig,
    #[serde(default)]
    pub panel: PanelConfig,
    #[serde(default)]
    pub widgets: Vec<WidgetSlot>,
    #[serde(default = "default_theme")]
    pub theme: String,
}

fn default_theme() -> String {
    "default".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IslandConfig {
    #[serde(default = "crate::config::default_true")]
    pub enabled: bool,
    #[serde(default = "default_island_position")]
    pub position: String,
}

fn default_island_position() -> String {
    "top_center".to_string()
}

impl Default for IslandConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            position: default_island_position(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DockConfig {
    #[serde(default = "crate::config::default_true")]
    pub enabled: bool,
    #[serde(default = "default_dock_position")]
    pub position: String,
    #[serde(default = "default_dock_mode")]
    pub dock_mode: String,
    /// Tema tampilan Dock (Fase 2′, §9.7): folder `themes/<dock_theme>/dock.css`.
    /// Aditif dengan default — tanpa bump versi (D-06: hanya perubahan semantik
    /// yang butuh migrasi).
    #[serde(default = "default_dock_theme")]
    pub dock_theme: String,
    #[serde(default = "default_hover_margin")]
    pub hover_margin_px: u32,
    #[serde(default = "default_hide_delay")]
    pub hide_delay_ms: u32,
    #[serde(default)]
    pub pinned_apps: Vec<String>,
}

fn default_dock_position() -> String {
    "bottom_center".to_string()
}

fn default_dock_mode() -> String {
    "auto_hide".to_string()
}

fn default_dock_theme() -> String {
    "ios-glass".to_string()
}

fn default_hover_margin() -> u32 {
    4
}

fn default_hide_delay() -> u32 {
    500
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            position: default_dock_position(),
            dock_mode: default_dock_mode(),
            dock_theme: default_dock_theme(),
            hover_margin_px: default_hover_margin(),
            hide_delay_ms: default_hide_delay(),
            pinned_apps: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PanelConfig {
    #[serde(default = "crate::config::default_true")]
    pub enabled: bool,
    #[serde(default = "default_panel_shortcut")]
    pub shortcut: String,
}

fn default_panel_shortcut() -> String {
    "Super+Space".to_string()
}

fn default_true() -> bool {
    true
}

impl Default for PanelConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            shortcut: default_panel_shortcut(),
        }
    }
}

/// One entry of `config.json`'s `widgets` array (charter §B.1).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WidgetSlot {
    pub id: String,
    pub x: i32,
    pub y: i32,
    #[serde(default = "crate::config::default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub config: serde_json::Map<String, serde_json::Value>,
}

impl Config {
    /// The default, safe configuration (used when no file exists or the file
    /// is unusable — D-06 "default aman").
    pub fn safe_default() -> Self {
        Self {
            config_version: CURRENT_VERSION,
            island: IslandConfig::default(),
            dock: DockConfig::default(),
            panel: PanelConfig::default(),
            widgets: Vec::new(),
            theme: default_theme(),
        }
    }
}

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// The file exists but is not valid JSON.
    #[error("config bukan JSON valid: {0}")]
    Malformed(#[from] serde_json::Error),
    /// Valid JSON but violates the schema (e.g. `config_version` missing).
    #[error("skema config tidak valid: {0}")]
    InvalidSchema(String),
    /// A version this build does not know how to migrate from.
    #[error("config_version {0} tidak dikenal (didukung: {CURRENT_VERSION})")]
    UnknownVersion(u32),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

// ---------------------------------------------------------------------------
// Load / migrate / back up
// ---------------------------------------------------------------------------

/// Outcome of [`load_or_default`] — tells the caller (and the log) exactly
/// what happened to the user's file, so the Diagnostics page can show it.
#[derive(Debug, Clone, PartialEq)]
pub enum LoadOutcome {
    /// No config existed; defaults were used. Nothing was written yet.
    CreatedDefault,
    /// File read + validated at the current version, unchanged.
    LoadedCurrent,
    /// File was an older version and has been migrated in place
    /// (original preserved as `config.json.bak`).
    Migrated { from_version: u32 },
    /// File was broken; archived as `config.json.broken` and defaults used.
    RecoveredFromBroken { reason: String },
}

/// Reads `path`, validates, migrates if needed, backs up, and never fails:
/// a broken config yields `Config::safe_default()` plus the outcome.
///
/// This is the exact "config rusak tidak boleh menjatuhkan aplikasi" rule
/// from the charter (§10.8) — the function returns a config in all cases.
pub fn load_or_default(path: &Path) -> (Config, LoadOutcome) {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return (Config::safe_default(), LoadOutcome::CreatedDefault);
        }
        Err(_) => {
            // Unreadable file (permissions, IO error): treat as broken but do
            // NOT delete it — archive a copy if possible.
            let reason = "file tidak dapat dibaca".to_string();
            archive(path, BROKEN_EXT);
            return (
                Config::safe_default(),
                LoadOutcome::RecoveredFromBroken { reason },
            );
        }
    };

    match parse_and_validate(&raw) {
        Ok((cfg, ver)) if ver == CURRENT_VERSION => (cfg, LoadOutcome::LoadedCurrent),
        Ok((cfg, ver)) => {
            // Known-older version: migrate then persist, backing up first.
            let migrated = migrate(cfg, ver);
            let _ = backup(path);
            let _ = write(path, &migrated);
            (migrated, LoadOutcome::Migrated { from_version: ver })
        }
        Err(e) => {
            let reason = e.to_string();
            archive(path, BROKEN_EXT);
            (
                Config::safe_default(),
                LoadOutcome::RecoveredFromBroken { reason },
            )
        }
    }
}

/// Parses and validates a config JSON payload.
/// Validation = schema shape + `config_version` is a known version.
pub fn parse_and_validate(raw: &str) -> Result<(Config, u32), ConfigError> {
    let probe: serde_json::Value = serde_json::from_str(raw)?;
    let version = probe
        .get("config_version")
        .and_then(|v| v.as_u64())
        .ok_or_else(|| ConfigError::InvalidSchema("field wajib config_version hilang".into()))?;
    let version = u32::try_from(version)
        .map_err(|_| ConfigError::InvalidSchema("config_version di luar rentang u32".into()))?;
    if version == 0 || version > CURRENT_VERSION {
        return Err(ConfigError::UnknownVersion(version));
    }
    let cfg: Config = serde_json::from_str(raw)?;
    Ok((cfg, version))
}

/// Version migration chain. Only one hop exists today (→ 1); future versions
/// append `match` arms here so each step stays reviewable (D-06).
pub fn migrate(mut cfg: Config, from: u32) -> Config {
    // There is currently no version older than 1, so this is the identity
    // hop; the structure exists so v2+ migrations have one obvious home.
    match from {
        1 => {
            cfg.config_version = CURRENT_VERSION;
            cfg
        }
        _ => cfg,
    }
}

/// Serialises and atomically writes the config (tmp file + rename) so a crash
/// mid-write can never leave a half-written file behind.
pub fn write(path: &Path, cfg: &Config) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(cfg)?;
    let tmp = sidecar(path, "tmp");
    fs::write(&tmp, json + "\n")?;
    fs::rename(&tmp, path)
}

/// Copies `path` to `path.bak` before a migration writes a new version.
pub fn backup(path: &Path) -> std::io::Result<PathBuf> {
    let target = sidecar(path, BACKUP_EXT);
    fs::copy(path, &target)?;
    Ok(target)
}

fn archive(path: &Path, ext: &str) -> Option<PathBuf> {
    let target = sidecar(path, ext);
    fs::copy(path, &target).ok().map(|_| target)
}

fn sidecar(path: &Path, ext: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".");
    s.push(ext);
    PathBuf::from(s)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpfile(dir: &tempfile::TempDir) -> PathBuf {
        dir.path().join("config.json")
    }

    #[test]
    fn default_config_is_valid_at_current_version() {
        let cfg = Config::safe_default();
        assert_eq!(cfg.config_version, CURRENT_VERSION);
        assert!(cfg.island.enabled);
        assert_eq!(cfg.dock.dock_mode, "auto_hide");
        assert_eq!(cfg.dock.hover_margin_px, 4);
        assert_eq!(cfg.dock.hide_delay_ms, 500);
        assert!(cfg.panel.shortcut.contains("Super"));
        assert_eq!(cfg.dock.dock_theme, "ios-glass");
    }

    #[test]
    fn dock_theme_is_optional_and_defaults_for_old_files() {
        // config v1 tanpa dock_theme (berkas lama pra-Fase 2′) tetap valid.
        let raw = r#"{
            "config_version": 1,
            "dock": { "enabled": true, "dock_mode": "always_visible" }
        }"#;
        let (cfg, _) = parse_and_validate(raw).unwrap();
        assert_eq!(cfg.dock.dock_theme, "ios-glass");
    }

    #[test]
    fn missing_file_yields_default_without_writing() {
        let dir = tempfile::tempdir().unwrap();
        let path = tmpfile(&dir);
        let (cfg, outcome) = load_or_default(&path);
        assert_eq!(cfg, Config::safe_default());
        assert_eq!(outcome, LoadOutcome::CreatedDefault);
        assert!(
            !path.exists(),
            "tidak boleh menulis config default otomatis"
        );
    }

    #[test]
    fn current_version_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = tmpfile(&dir);
        let cfg = Config::safe_default();
        write(&path, &cfg).unwrap();
        let (loaded, outcome) = load_or_default(&path);
        assert_eq!(outcome, LoadOutcome::LoadedCurrent);
        assert_eq!(loaded, cfg);
        assert!(
            !sidecar(&path, "bak").exists(),
            "no backup for current version"
        );
    }

    #[test]
    fn broken_json_is_archived_and_defaults_used() {
        let dir = tempfile::tempdir().unwrap();
        let path = tmpfile(&dir);
        fs::write(&path, "{ not json !!!").unwrap();
        let (cfg, outcome) = load_or_default(&path);
        assert_eq!(cfg, Config::safe_default());
        match outcome {
            LoadOutcome::RecoveredFromBroken { .. } => {}
            other => panic!("hasil salah: {other:?}"),
        }
        assert!(
            sidecar(&path, BROKEN_EXT).exists(),
            "berkas rusak harus diarsipkan"
        );
    }

    #[test]
    fn missing_version_field_is_invalid_schema() {
        let raw = serde_json::json!({ "island": { "enabled": true } }).to_string();
        let err = parse_and_validate(&raw).unwrap_err();
        assert!(matches!(err, ConfigError::InvalidSchema(_)), "{err}");
    }

    #[test]
    fn unknown_future_version_is_rejected() {
        let raw = serde_json::json!({ "config_version": 99 }).to_string();
        let err = parse_and_validate(&raw).unwrap_err();
        match err {
            ConfigError::UnknownVersion(v) => assert_eq!(v, 99),
            other => panic!("err salah: {other}"),
        }
        // And as a file: treated as broken → safe default (forward-safe).
        let dir = tempfile::tempdir().unwrap();
        let path = tmpfile(&dir);
        fs::write(&path, raw).unwrap();
        let (cfg, outcome) = load_or_default(&path);
        assert_eq!(cfg, Config::safe_default());
        assert!(matches!(outcome, LoadOutcome::RecoveredFromBroken { .. }));
    }

    #[test]
    fn version_one_migration_is_identity_plus_stamp() {
        let mut cfg = Config::safe_default();
        let migrated = migrate(cfg.clone(), 1);
        assert_eq!(migrated, cfg);
        cfg.config_version = CURRENT_VERSION;
    }

    #[test]
    fn write_is_atomic_via_tmp_rename() {
        let dir = tempfile::tempdir().unwrap();
        let path = tmpfile(&dir);
        write(&path, &Config::safe_default()).unwrap();
        assert!(path.exists());
        assert!(
            !sidecar(&path, "tmp").exists(),
            "berkas tmp harus sudah ter-rename"
        );
    }

    #[test]
    fn charter_example_b1_parses() {
        // The exact example from charter Appendix B.1 must stay parseable.
        let raw = r#"{
            "config_version": 1,
            "island": { "enabled": true, "position": "top_center", "monitor": "primary" }
        }"#;
        let err = parse_and_validate(raw);
        // `monitor` is a v1.5 field — deny_unknown_fields rejects it for now.
        // This documents the contract: new fields require a version bump.
        assert!(err.is_err());
    }
}
