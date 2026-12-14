//! Widget manifest validation (charter D-05, §10.7) — Phase 1 ships the
//! **schema and validator**; scanning/WebView lifecycle is Phase 2.

use serde::{Deserialize, Serialize};

/// Known permissions — the allowlist is closed (D-05: "izin baru hanya
/// ditambahkan lewat revisi dokumen").
pub const KNOWN_PERMISSIONS: &[&str] = &["network", "mpris:read", "system:read"];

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
    Ok(m)
}

fn is_kebab_case(s: &str) -> bool {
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
            let err = validate_manifest(&raw, bad);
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
}
