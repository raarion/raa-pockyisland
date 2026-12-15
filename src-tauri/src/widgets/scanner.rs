//! Pemindai folder `widgets/` (charter §9.5, D-05): setiap sub-folder dengan
//! `widget.json` valid adalah satu widget; folder tanpa manifest valid
//! **tidak dimuat** dan alasannya dikembalikan untuk ditulis ke log.
//!
//! Folder yang diawali `_` (mis. `_template`) dikecualikan secara resmi —
//! itu ruang nama cadangan, bukan widget.

use std::fs;
use std::path::Path;

use serde::Serialize;

use super::manifest::{validate_manifest, ManifestError, WidgetManifest};

/// Folder prefix yang dikecualikan dari pemindaian (template, catatan).
pub const RESERVED_PREFIX: char = '_';

/// Satu folder yang ditolak beserta alasannya (untuk log, §9.5).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RejectedWidget {
    pub folder: String,
    pub reason: ManifestError,
}

/// Hasil pemindaian satu folder `widgets/` — selalu sukses; penolakan
/// tercatat di `rejected`, bukan menggagalkan pemindaian (isolasi error).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ScanReport {
    /// Manifest valid, terurut berdasarkan `id` (deterministik).
    pub widgets: Vec<WidgetManifest>,
    /// Folder yang ditolak + alasannya.
    pub rejected: Vec<RejectedWidget>,
    /// Folder resmi yang dilewati (prefix `_`).
    pub skipped: Vec<String>,
}

impl ScanReport {
    /// Mencari manifest berdasarkan id widget.
    pub fn find(&self, id: &str) -> Option<&WidgetManifest> {
        self.widgets.iter().find(|m| m.id == id)
    }
}

/// Memindai `root` dan memvalidasi setiap sub-folder. Urutan hasil stabil
/// (nama folder terurut) agar auto-slot dan log dapat direproduksi.
pub fn scan_dir(root: &Path) -> ScanReport {
    let mut report = ScanReport::default();
    let Ok(entries) = fs::read_dir(root) else {
        return report; // folder belum ada → nol widget, bukan error
    };

    let mut folders: Vec<String> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    folders.sort();

    for folder in folders {
        if folder.starts_with(RESERVED_PREFIX) {
            report.skipped.push(folder);
            continue;
        }
        let dir = root.join(&folder);
        match read_and_validate(&dir, &folder) {
            Ok(m) => report.widgets.push(m),
            Err(reason) => report.rejected.push(RejectedWidget { folder, reason }),
        }
    }
    report
}

/// Baca `widget.json` + validasi manifest + wajib `index.html` (§10.7).
fn read_and_validate(dir: &Path, folder: &str) -> Result<WidgetManifest, ManifestError> {
    let manifest_path = dir.join("widget.json");
    if !manifest_path.is_file() {
        return Err(ManifestError::MissingManifest);
    }
    let raw = fs::read_to_string(&manifest_path)
        .map_err(|e| ManifestError::MalformedJson(format!("tidak terbaca: {e}")))?;
    let manifest = validate_manifest(&raw, folder)?;
    if !dir.join("index.html").is_file() {
        return Err(ManifestError::MissingField(
            "index.html (berkas wajib)".into(),
        ));
    }
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_minimal_widget(root: &Path, id: &str) {
        let dir = root.join(id);
        fs::create_dir_all(&dir).unwrap();
        let manifest = format!(
            r#"{{"id": "{id}", "name": "{id}", "version": "1.0.0", "width": 100, "height": 100}}"#
        );
        fs::write(dir.join("widget.json"), manifest).unwrap();
        fs::write(dir.join("index.html"), "<p>ok</p>").unwrap();
    }

    #[test]
    fn valid_folders_are_loaded_sorted() {
        let dir = tempfile::tempdir().unwrap();
        write_minimal_widget(dir.path(), "jam-analog");
        write_minimal_widget(dir.path(), "cuaca");
        let report = scan_dir(dir.path());
        let ids: Vec<&str> = report.widgets.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, vec!["cuaca", "jam-analog"], "terurut & deterministik");
        assert!(report.rejected.is_empty());
    }

    #[test]
    fn missing_manifest_is_rejected_with_reason() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("tanpa-manifest")).unwrap();
        let report = scan_dir(dir.path());
        assert_eq!(report.widgets.len(), 0);
        assert_eq!(report.rejected.len(), 1);
        assert_eq!(report.rejected[0].folder, "tanpa-manifest");
        assert_eq!(report.rejected[0].reason, ManifestError::MissingManifest);
    }

    #[test]
    fn manifest_without_index_html_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let w = dir.path().join("tanpa-html");
        fs::create_dir_all(&w).unwrap();
        fs::write(
            w.join("widget.json"),
            r#"{"id": "tanpa-html", "name": "X", "version": "1", "width": 64, "height": 64}"#,
        )
        .unwrap();
        let report = scan_dir(dir.path());
        assert!(report.widgets.is_empty());
        assert!(matches!(
            report.rejected[0].reason,
            ManifestError::MissingField(_)
        ));
    }

    #[test]
    fn reserved_folders_are_skipped_not_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let t = dir.path().join("_template");
        fs::create_dir_all(&t).unwrap();
        fs::write(t.join("widget.json"), "bukan json").unwrap();
        let report = scan_dir(dir.path());
        assert!(report.widgets.is_empty());
        assert!(report.rejected.is_empty(), "_template bukan penolakan");
        assert_eq!(report.skipped, vec!["_template".to_string()]);
    }

    #[test]
    fn missing_root_is_empty_report() {
        let report = scan_dir(Path::new("/tidak/ada/seperti/in"));
        assert_eq!(report, ScanReport::default());
    }

    #[test]
    fn files_in_root_are_ignored() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("README.md"), "bukan widget").unwrap();
        let report = scan_dir(dir.path());
        assert!(report.widgets.is_empty());
        assert!(report.rejected.is_empty());
    }

    /// Gate konten bawaan: setiap folder widget yang dikirim repo harus lulus
    /// validasi penuh (manifest + index.html) — rusak satu, CI merah.
    #[test]
    fn shipped_widgets_are_valid() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../widgets");
        let report = scan_dir(&root);
        assert!(
            !report.widgets.is_empty(),
            "repo harus mengirim widget bawaan di widgets/"
        );
        assert!(
            report.rejected.is_empty(),
            "ada widget bawaan tidak valid: {:?}",
            report.rejected
        );
        assert!(
            report.skipped.contains(&"_template".to_string()),
            "template resmi harus ada"
        );
    }
}
