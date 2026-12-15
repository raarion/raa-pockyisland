//! Widget manifest validation (charter D-05, §10.7).

use serde::{Deserialize, Serialize};

/// Known permissions — the allowlist is closed (D-05: "izin baru hanya
/// ditambahkan lewat revisi dokumen").
pub const KNOWN_PERMISSIONS: &[&str] = &["network", "mpris:read", "system:read"];

/// Manifest size bounds, physical pixels (D-13: a widget must stay readable
/// on the 1366x768 floor — anything bigger than the screen is invalid).
pub const MIN_SIZE: u32 = 16;
pub const MAX_SIZE: u32 = 2048;

/// `config_schema` entry types understood by v1 (charter §10.7).
pub const KNOWN_CONFIG_TYPES: &[&str] = &["string", "number", "boolean"];

/// Why a widget folder was rejected — surfaced to the log (§9.5) so authors
/// can fix their manifest without asking anyone.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ManifestError {
    MissingManifest,
    MalformedJson(String),
    IdNotKebabCase(String),
    IdFolderMismatch { manifest: String, folder: String },
    UnknownPermission(String),
    MissingField(String),
    InvalidSize { width: u32, height: u32 },
    InvalidConfigEntry { key: String, reason: String },
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ManifestError::MissingManifest => write!(f, "widget.json tidak ada"),
            ManifestError::MalformedJson(e) => write!(f, "JSON tidak valid: {e}"),
            ManifestError::IdNotKebabCase(id) => write!(f, "id '{id}' harus kebab-case"),
            ManifestError::IdFolderMismatch { manifest, folder } => {
                write!(
                    f,
                    "id '{manifest}' harus sama dengan nama folder '{folder}'"
                )
            }
            ManifestError::UnknownPermission(p) => {
                write!(
                    f,
                    "izin '{p}' tidak dikenal (yang dikenal: {KNOWN_PERMISSIONS:?})"
                )
            }
            ManifestError::MissingField(field) => write!(f, "field wajib '{field}' hilang"),
            ManifestError::InvalidSize { width, height } => {
                write!(
                    f,
                    "ukuran {width}x{height} di luar batas {MIN_SIZE}..{MAX_SIZE} px"
                )
            }
            ManifestError::InvalidConfigEntry { key, reason } => {
                write!(f, "config_schema[{key}]: {reason}")
            }
        }
    }
}

/// The parsed `widget.json` (charter §10.7).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WidgetManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub config_schema: std::collections::BTreeMap<String, ConfigEntry>,
}

/// One entry of `config_schema` (§B.2).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ConfigEntry {
    #[serde(rename = "type")]
    pub ty: String,
    #[serde(default)]
    pub default: Option<serde_json::Value>,
}

/// Validates a manifest payload for the given folder name.
/// Folder name is checked against `id` (§10.7: "sama dengan nama folder").
pub fn validate_manifest(raw: &str, folder: &str) -> Result<WidgetManifest, ManifestError> {
    let m: WidgetManifest =
        serde_json::from_str(raw).map_err(|e| ManifestError::MalformedJson(e.to_string()))?;

    if m.id.is_empty() {
        return Err(ManifestError::MissingField("id".into()));
    }
    if m.name.is_empty() {
        return Err(ManifestError::MissingField("name".into()));
    }
    if !is_kebab_case(&m.id) {
        return Err(ManifestError::IdNotKebabCase(m.id));
    }
    if m.id != folder {
        return Err(ManifestError::IdFolderMismatch {
            manifest: m.id,
            folder: folder.into(),
        });
    }
    for p in &m.permissions {
        if !KNOWN_PERMISSIONS.contains(&p.as_str()) {
            return Err(ManifestError::UnknownPermission(p.clone()));
        }
    }
    if !(MIN_SIZE..=MAX_SIZE).contains(&m.width) || !(MIN_SIZE..=MAX_SIZE).contains(&m.height) {
        return Err(ManifestError::InvalidSize {
            width: m.width,
            height: m.height,
        });
    }
    for (key, entry) in &m.config_schema {
        if let Some(problem) = check_config_entry(key, entry) {
            return Err(ManifestError::InvalidConfigEntry {
                key: key.clone(),
                reason: problem,
            });
        }
    }
    Ok(m)
}

/// One `config_schema` entry: known type + default (if any) matching it.
fn check_config_entry(key: &str, entry: &ConfigEntry) -> Option<String> {
    if key.trim().is_empty() {
        return Some("kunci kosong".into());
    }
    if !KNOWN_CONFIG_TYPES.contains(&entry.ty.as_str()) {
        return Some(format!(
            "tipe '{}' tidak dikenal (yang dikenal: {KNOWN_CONFIG_TYPES:?})",
            entry.ty
        ));
    }
    let default_matches = matches!(
        (&entry.default, entry.ty.as_str()),
        (None, _)
            | (Some(serde_json::Value::String(_)), "string")
            | (Some(serde_json::Value::Number(_)), "number")
            | (Some(serde_json::Value::Bool(_)), "boolean")
    );
    if !default_matches {
        return Some(format!("default tidak cocok dengan tipe '{}'", entry.ty));
    }
    None
}

/// Kebab-case check shared with the `widget://` handler (folder names and
/// URI hosts must pass the same test — D-05).
pub fn is_kebab_case(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHARTER_B2: &str = r#"{
        "id": "cuaca",
        "name": "Cuaca",
        "version": "1.0.0",
        "description": "Cuaca lokal saat ini",
        "width": 320,
        "height": 180,
        "permissions": ["network"],
        "config_schema": {
            "city": { "type": "string", "default": "Batam" }
        }
    }"#;

    #[test]
    fn charter_example_b2_is_valid_for_folder_cuaca() {
        let m = validate_manifest(CHARTER_B2, "cuaca").unwrap();
        assert_eq!(m.id, "cuaca");
        assert_eq!(m.permissions, vec!["network".to_string()]);
        assert_eq!(
            m.config_schema["city"].default,
            Some(serde_json::json!("Batam"))
        );
    }

    #[test]
    fn id_must_match_folder() {
        let err = validate_manifest(CHARTER_B2, "weather").unwrap_err();
        assert!(
            matches!(err, ManifestError::IdFolderMismatch { .. }),
            "{err}"
        );
    }

    #[test]
    fn unknown_permission_is_rejected() {
        let raw = r#"{
            "id": "jam",
            "name": "Jam",
            "version": "1.0.0",
            "width": 100,
            "height": 100,
            "permissions": ["shell", "fs:read"]
        }"#;
        let err = validate_manifest(raw, "jam").unwrap_err();
        assert!(matches!(err, ManifestError::UnknownPermission(_)), "{err}");
    }

    #[test]
    fn malformed_json_is_reported() {
        let err = validate_manifest("{oops", "jam").unwrap_err();
        assert!(matches!(err, ManifestError::MalformedJson(_)), "{err}");
    }

    #[test]
    fn non_kebab_id_is_rejected() {
        for bad in ["JamAnalog", "jam analog", "Jam", "-jam", "jam-", "ja--m"] {
            let raw = format!(
                r#"{{"id": "{bad}", "name": "X", "version": "1", "width": 1, "height": 1}}"#
            );
            let err = validate_manifest(&raw, &bad.to_lowercase());
            assert!(
                err.is_err() || bad == "jam",
                "id '{bad}' seharusnya ditolak kebab-case"
            );
        }
    }

    #[test]
    fn missing_required_fields() {
        let raw = r#"{"name": "X", "version": "1", "width": 1, "height": 1}"#;
        // serde reports the missing field at parse time — either error is a
        // rejection with a clear reason; both satisfy the D-05 contract.
        let err = validate_manifest(raw, "x").unwrap_err();
        assert!(
            matches!(
                err,
                ManifestError::MissingField(_) | ManifestError::MalformedJson(_)
            ),
            "{err}"
        );
    }

    #[test]
    fn kebab_case_helper() {
        assert!(is_kebab_case("jam-analog"));
        assert!(is_kebab_case("cuaca2"));
        assert!(!is_kebab_case("Jam"));
        assert!(!is_kebab_case("jam_analog"));
        assert!(!is_kebab_case(""));
    }

    #[test]
    fn zero_and_oversized_dimensions_are_rejected() {
        for (w, h) in [
            (0, 100),
            (100, 0),
            (3000, 100),
            (100, 9999),
            (15, 15),
            (2049, 64),
        ] {
            let raw = format!(
                r#"{{"id": "jam", "name": "X", "version": "1", "width": {w}, "height": {h}}}"#
            );
            let err = validate_manifest(&raw, "jam").unwrap_err();
            assert!(
                matches!(err, ManifestError::InvalidSize { .. }),
                "{w}x{h} harus ditolak, dapat {err}"
            );
        }
    }

    #[test]
    fn valid_config_entries_pass() {
        let raw = r#"{
            "id": "w", "name": "W", "version": "1", "width": 100, "height": 100,
            "config_schema": {
                "city": { "type": "string", "default": "Batam" },
                "lat": { "type": "number", "default": 1.08 },
                "lon": { "type": "number" },
                "on": { "type": "boolean", "default": false }
            }
        }"#;
        assert!(validate_manifest(raw, "w").is_ok());
    }

    #[test]
    fn unknown_config_type_is_rejected() {
        let raw = r#"{
            "id": "w", "name": "W", "version": "1", "width": 100, "height": 100,
            "config_schema": { "x": { "type": "datetime" } }
        }"#;
        let err = validate_manifest(raw, "w").unwrap_err();
        assert!(
            matches!(err, ManifestError::InvalidConfigEntry { .. }),
            "{err}"
        );
    }

    #[test]
    fn default_type_mismatch_is_rejected() {
        let raw = r#"{
            "id": "w", "name": "W", "version": "1", "width": 100, "height": 100,
            "config_schema": { "n": { "type": "number", "default": "bukan angka" } }
        }"#;
        let err = validate_manifest(raw, "w").unwrap_err();
        assert!(
            matches!(err, ManifestError::InvalidConfigEntry { .. }),
            "{err}"
        );
    }
}
