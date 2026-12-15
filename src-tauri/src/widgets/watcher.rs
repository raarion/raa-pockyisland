//! Klasifikasi peristiwa file watcher untuk hot reload (§9.5). Murni:
//! `notify` hanya mengirim path; keputusan apa yang harus dilakukan
//! (reload / recreate / tema) dihitung di sini agar teruji unit.

use std::collections::BTreeMap;
use std::path::Path;

/// Jeda debounce: banyak event beruntun (mis. editor menulis beberapa berkas)
/// menjadi satu batch sebelum aksi diambil — pola yang sama dengan D-14.
pub const DEBOUNCE_MS: u64 = 200;

/// Rencana aksi dari satu batch peristiwa watcher.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChangePlan {
    /// id widget → apakah `widget.json` ikut berubah (recreate window),
    /// false = hanya konten (reload halaman).
    pub widgets: BTreeMap<String, bool>,
    /// Ada perubahan di bawah `themes/` → semua jendela diperingatkan.
    pub theme_changed: bool,
}

/// Mengklasifikasikan path yang berubah menjadi [`ChangePlan`]. Path di luar
/// kedua root diabaikan; berkas langsung di bawah root widget (bukan folder
/// widget) juga diabaikan.
pub fn classify_changes<P: AsRef<Path>>(
    paths: impl IntoIterator<Item = P>,
    widgets_root: &Path,
    themes_root: &Path,
) -> ChangePlan {
    let mut plan = ChangePlan::default();
    for path in paths {
        let path = path.as_ref();
        if let Ok(rel) = path.strip_prefix(widgets_root) {
            let Some(folder) = rel.components().next() else {
                continue; // berkas lepas di root widgets/ — bukan widget
            };
            let Some(id) = folder.as_os_str().to_str() else {
                continue;
            };
            if id.starts_with(super::scanner::RESERVED_PREFIX)
                || !super::manifest::is_kebab_case(id)
            {
                continue; // folder reservasi / bukan nama widget valid
            }
            let manifest_changed = rel.components().any(|c| c.as_os_str() == "widget.json");
            let entry = plan.widgets.entry(id.to_string()).or_insert(false);
            *entry = *entry || manifest_changed;
        } else if path.starts_with(themes_root) {
            plan.theme_changed = true;
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn content_change_marks_widget_without_manifest() {
        let root = Path::new("/w");
        let plan = classify_changes(
            [
                PathBuf::from("/w/jam-analog/style.css"),
                PathBuf::from("/w/jam-analog/script.js"),
            ]
            .iter(),
            root,
            Path::new("/t"),
        );
        assert_eq!(plan.widgets.get("jam-analog"), Some(&false));
        assert!(!plan.theme_changed);
    }

    #[test]
    fn manifest_change_marks_recreate() {
        let plan = classify_changes(
            [PathBuf::from("/w/cuaca/widget.json")].iter(),
            Path::new("/w"),
            Path::new("/t"),
        );
        assert_eq!(plan.widgets.get("cuaca"), Some(&true));
    }

    #[test]
    fn mixed_batch_merges_both() {
        let plan = classify_changes(
            [
                PathBuf::from("/w/jam-analog/script.js"),
                PathBuf::from("/w/jam-analog/widget.json"),
                PathBuf::from("/t/default/variables.css"),
            ]
            .iter(),
            Path::new("/w"),
            Path::new("/t"),
        );
        assert_eq!(plan.widgets.get("jam-analog"), Some(&true));
        assert!(plan.theme_changed);
    }

    #[test]
    fn template_and_root_files_are_ignored() {
        let plan = classify_changes(
            [
                PathBuf::from("/w/_template/style.css"),
                PathBuf::from("/w/README.md"),
                PathBuf::from("/other/place/x.css"),
            ]
            .iter(),
            Path::new("/w"),
            Path::new("/t"),
        );
        assert!(plan.widgets.is_empty());
        assert!(!plan.theme_changed);
    }

    #[test]
    fn nested_theme_files_set_theme_flag() {
        let plan = classify_changes(
            [
                PathBuf::from("/t/ios-glass/dock.css"),
                PathBuf::from("/t/new/dock.css"),
            ]
            .iter(),
            Path::new("/w"),
            Path::new("/t"),
        );
        assert!(plan.theme_changed);
        assert!(plan.widgets.is_empty());
    }
}
