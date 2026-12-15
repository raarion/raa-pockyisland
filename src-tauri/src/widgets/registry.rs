//! Registry widget: menggabungkan slot `config.json` (§B.1) dengan hasil
//! pemindaian folder, plus **auto-slot** — inti dari janji produk
//! "Tambah Widget = Tambah Folder" (Fase 2′): widget valid yang belum punya
//! slot mendapat slot aktif otomatis dengan posisi default, lalu slot itu
//! ditulis balik ke config agar posisinya bisa diedit pengguna.

use serde_json::{Map, Value};

use super::manifest::WidgetManifest;
use super::scanner::ScanReport;
use crate::config::WidgetSlot;
use crate::system::MonitorGeometry;

/// Margin (px logis) widget pertama dari tepi layar.
pub const AUTO_MARGIN: i32 = 24;
/// Jarak (px logis) antar widget bertumpuk.
pub const AUTO_GAP: i32 = 16;

/// Slot aktif + manifest + config final-nya (default schema ⊕ config user).
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedWidget {
    pub manifest: WidgetManifest,
    /// Posisi px logis, relatif terhadap origin monitor primer.
    pub x: i32,
    pub y: i32,
    /// Config widget yang sudah digabung dengan default schema.
    pub config: Map<String, Value>,
}

/// Hasil [`resolve_slots`]: widget siap-render + masalah untuk ditulis ke log
/// (slot unknown / duplikat bukan error fatal — aplikasi tetap jalan).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SlotResolution {
    pub widgets: Vec<ResolvedWidget>,
    /// Pesan log (satu per masalah): slot tanpa manifest, duplikat, dll.
    pub warnings: Vec<String>,
}

/// Menggabungkan slot aktif dengan manifest hasil scan. Slot tanpa manifest
/// diabaikan (dengan warning); duplikat id diabaikan; widget error tetap
/// terisolasi dari slot lain.
pub fn resolve_slots(slots: &[WidgetSlot], report: &ScanReport) -> SlotResolution {
    let mut out = SlotResolution::default();
    let mut seen: Vec<&str> = Vec::new();

    for slot in slots.iter().filter(|s| s.enabled) {
        let Some(manifest) = report.find(&slot.id) else {
            out.warnings.push(format!(
                "widget '{}' tidak ada di folder widgets/ — slot diabaikan",
                slot.id
            ));
            continue;
        };
        if seen.contains(&slot.id.as_str()) {
            out.warnings.push(format!(
                "slot ganda untuk '{}' — hanya yang pertama dipakai",
                slot.id
            ));
            continue;
        }
        seen.push(&slot.id);
        let (config, merge_warnings) = merged_config(manifest, &slot.config);
        out.warnings.extend(merge_warnings);
        out.widgets.push(ResolvedWidget {
            manifest: manifest.clone(),
            x: slot.x,
            y: slot.y,
            config,
        });
    }
    out
}

/// Default dari `config_schema` ⊕ nilai user. Kunci tak dikenal diabaikan;
/// nilai dengan tipe salah diganti default — keduanya dilaporkan sebagai
/// warning agar pengguna tahu config-nya diabaikan (input tidak tepercaya,
/// charter §10.6).
pub fn merged_config(
    manifest: &WidgetManifest,
    user: &Map<String, Value>,
) -> (Map<String, Value>, Vec<String>) {
    let mut out = Map::new();
    let mut warnings = Vec::new();

    for (key, entry) in &manifest.config_schema {
        let default = entry.default.clone().unwrap_or(Value::Null);
        let value = match user.get(key) {
            None => default,
            Some(v) if value_matches_type(v, &entry.ty) => v.clone(),
            Some(v) => {
                warnings.push(format!(
                    "config '{}' pada widget '{}' punya tipe salah ({}) — dipakai default",
                    key, manifest.id, v
                ));
                default
            }
        };
        out.insert(key.clone(), value);
    }
    for key in user.keys() {
        if !manifest.config_schema.contains_key(key) {
            warnings.push(format!(
                "kunci config '{}' tidak ada di skema widget '{}' — diabaikan",
                key, manifest.id
            ));
        }
    }
    (out, warnings)
}

fn value_matches_type(v: &Value, ty: &str) -> bool {
    matches!(
        (ty, v),
        ("string", Value::String(_)) | ("number", Value::Number(_)) | ("boolean", Value::Bool(_))
    )
}

/// Auto-slot: id manifest tanpa slot apa pun (aktif maupun mati) mendapat
/// slot aktif baru dengan posisi dari [`auto_positions`]. Mengembalikan daftar
/// id yang ditambahkan (kosong = tidak ada perubahan config).
pub fn assign_missing_slots(
    slots: &mut Vec<WidgetSlot>,
    report: &ScanReport,
    monitor: &MonitorGeometry,
) -> Vec<String> {
    let known: Vec<&str> = slots.iter().map(|s| s.id.as_str()).collect();
    let missing: Vec<&WidgetManifest> = report
        .widgets
        .iter()
        .filter(|m| !known.contains(&m.id.as_str()))
        .collect();
    if missing.is_empty() {
        return Vec::new();
    }

    let logical_w = (monitor.width as f64 / monitor.scale).round() as i32;
    let logical_h = (monitor.height as f64 / monitor.scale).round() as i32;
    let sizes: Vec<(u32, u32)> = missing.iter().map(|m| (m.width, m.height)).collect();
    let positions = auto_positions(logical_w, logical_h, &sizes);

    let mut added = Vec::new();
    for (m, (x, y)) in missing.iter().zip(positions) {
        slots.push(WidgetSlot {
            id: m.id.clone(),
            x,
            y,
            enabled: true,
            config: Map::new(),
        });
        added.push(m.id.clone());
    }
    added
}

/// Posisi default widget baru: kolom di tepi kanan monitor, menumpuk ke bawah,
/// membungkus ke kolom kiri berikutnya bila layar penuh (D-13: semua harus
/// tetap di dalam 1366x768).
pub fn auto_positions(monitor_w: i32, monitor_h: i32, sizes: &[(u32, u32)]) -> Vec<(i32, i32)> {
    let mut out = Vec::with_capacity(sizes.len());
    let mut column_right = monitor_w - AUTO_MARGIN;
    let mut top = AUTO_MARGIN;
    let column_bottom_limit = monitor_h - AUTO_MARGIN;

    for &(w, h) in sizes {
        let (w, h) = (w as i32, h as i32);
        if top + h > column_bottom_limit && top > AUTO_MARGIN {
            // kolom penuh → geser satu kolom ke kiri
            column_right -= w + AUTO_GAP;
            top = AUTO_MARGIN;
        }
        out.push((column_right - w, top));
        top += h + AUTO_GAP;
    }
    out
}

/// Menjaga slot tetap di dalam monitor primer (clamp longgar, D-13): widget
/// yang digeser keluar layar oleh edit manual tetap terlihat sedikit.
pub fn clamp_slot(x: i32, y: i32, w: u32, h: u32, monitor: &MonitorGeometry) -> (i32, i32) {
    let scale = monitor.scale;
    let w = (w as f64 * scale).round() as i32;
    let h = (h as f64 * scale).round() as i32;
    let max_x = monitor.x + monitor.width as i32 - w.min(monitor.width as i32);
    let max_y = monitor.y + monitor.height as i32 - h.min(monitor.height as i32);
    let x = x.clamp(monitor.x, max_x.max(monitor.x));
    let y = y.clamp(monitor.y, max_y.max(monitor.y));
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::WidgetSlot;
    use std::collections::BTreeMap;

    fn manifest(id: &str) -> WidgetManifest {
        WidgetManifest {
            id: id.into(),
            name: id.into(),
            version: "1.0.0".into(),
            description: String::new(),
            width: 220,
            height: 220,
            permissions: Vec::new(),
            config_schema: BTreeMap::new(),
        }
    }

    fn report_with(ids: &[&str]) -> ScanReport {
        ScanReport {
            widgets: ids.iter().map(|i| manifest(i)).collect(),
            ..Default::default()
        }
    }

    fn slot(id: &str, x: i32, y: i32) -> WidgetSlot {
        WidgetSlot {
            id: id.into(),
            x,
            y,
            enabled: true,
            config: Map::new(),
        }
    }

    #[test]
    fn enabled_slots_with_manifests_resolve() {
        let report = report_with(&["jam-analog", "cuaca"]);
        let res = resolve_slots(
            &[slot("jam-analog", 40, 40), slot("cuaca", 40, 300)],
            &report,
        );
        assert_eq!(res.widgets.len(), 2);
        assert_eq!(res.widgets[0].x, 40);
        assert!(res.warnings.is_empty());
    }

    #[test]
    fn disabled_slots_resolve_to_nothing() {
        let report = report_with(&["jam-analog"]);
        let mut s = slot("jam-analog", 0, 0);
        s.enabled = false;
        assert!(resolve_slots(std::slice::from_ref(&s), &report)
            .widgets
            .is_empty());
    }

    #[test]
    fn unknown_slot_is_skipped_with_warning() {
        let report = report_with(&["jam-analog"]);
        let res = resolve_slots(&[slot("tidak-ada", 0, 0)], &report);
        assert!(res.widgets.is_empty());
        assert_eq!(res.warnings.len(), 1);
        assert!(res.warnings[0].contains("tidak ada di folder"));
    }

    #[test]
    fn duplicate_slot_keeps_first_only() {
        let report = report_with(&["jam-analog"]);
        let res = resolve_slots(
            &[slot("jam-analog", 10, 10), slot("jam-analog", 99, 99)],
            &report,
        );
        assert_eq!(res.widgets.len(), 1);
        assert_eq!(res.widgets[0].x, 10);
        assert!(res.warnings.iter().any(|w| w.contains("ganda")));
    }

    #[test]
    fn user_config_overrides_default_of_matching_type() {
        let mut m = manifest("cuaca");
        m.config_schema.insert(
            "city".into(),
            crate::widgets::manifest::ConfigEntry {
                ty: "string".into(),
                default: Some(Value::String("Batam".into())),
            },
        );
        let mut user = Map::new();
        user.insert("city".into(), Value::String("Jakarta".into()));

        let (cfg, warns) = merged_config(&m, &user);
        assert_eq!(cfg["city"], Value::String("Jakarta".into()));
        assert!(warns.is_empty());
    }

    #[test]
    fn wrong_type_falls_back_to_default_with_warning() {
        let mut m = manifest("cuaca");
        m.config_schema.insert(
            "lat".into(),
            crate::widgets::manifest::ConfigEntry {
                ty: "number".into(),
                default: Some(serde_json::json!(1.0)),
            },
        );
        let mut user = Map::new();
        user.insert("lat".into(), Value::String("bukan angka".into()));

        let (cfg, warns) = merged_config(&m, &user);
        assert_eq!(cfg["lat"], serde_json::json!(1.0));
        assert!(warns.iter().any(|w| w.contains("tipe salah")));
    }

    #[test]
    fn unknown_config_keys_are_ignored_with_warning() {
        let mut m = manifest("jam-analog");
        m.config_schema.insert(
            "zona".into(),
            crate::widgets::manifest::ConfigEntry {
                ty: "string".into(),
                default: None,
            },
        );
        let mut user = Map::new();
        user.insert("haram".into(), Value::Bool(true));

        let (cfg, warns) = merged_config(&m, &user);
        assert_eq!(cfg.get("haram"), None);
        assert_eq!(cfg.get("zona"), Some(&Value::Null));
        assert!(warns.iter().any(|w| w.contains("haram")));
    }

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
    fn missing_widgets_get_enabled_slots() {
        let report = report_with(&["jam-analog", "cuaca"]);
        let mut slots = vec![slot("jam-analog", 40, 40)];
        let added = assign_missing_slots(&mut slots, &report, &monitor_1366x768());
        assert_eq!(added, vec!["cuaca".to_string()]);
        assert_eq!(slots.len(), 2);
        let cuaca = slots.iter().find(|s| s.id == "cuaca").unwrap();
        assert!(cuaca.enabled);
    }

    #[test]
    fn existing_disabled_slot_is_not_duplicated() {
        let report = report_with(&["jam-analog"]);
        let mut s = slot("jam-analog", 0, 0);
        s.enabled = false;
        let mut slots = vec![s];
        assert!(assign_missing_slots(&mut slots, &report, &monitor_1366x768()).is_empty());
        assert_eq!(slots.len(), 1);
    }

    #[test]
    fn auto_positions_stack_right_edge_inside_screen() {
        let positions = auto_positions(1366, 768, &[(220, 220), (220, 220), (220, 220)]);
        assert_eq!(positions.len(), 3);
        for (x, y) in &positions {
            assert!(*x >= 0 && *x + 220 <= 1366, "x={x} keluar layar");
            assert!(*y >= 0 && *y + 220 <= 768, "y={y} keluar layar");
        }
        // tumpuk ke bawah: y meningkat, x tetap
        assert!(positions[1].1 > positions[0].1);
        assert_eq!(positions[0].0, positions[1].0);
    }

    #[test]
    fn auto_positions_wrap_to_new_column_when_full() {
        // 5 widget 220x220 pada layar 768 tinggi → wajib bungkus kolom.
        let sizes = [(220u32, 220u32); 5];
        let positions = auto_positions(1366, 768, &sizes);
        let distinct_x: std::collections::BTreeSet<i32> =
            positions.iter().map(|(x, _)| *x).collect();
        assert!(
            distinct_x.len() >= 2,
            "harus ada lebih dari satu kolom: {positions:?}"
        );
        for (x, y) in &positions {
            assert!(*x >= 0 && *x + 220 <= 1366);
            assert!(*y >= 0 && *y + 220 <= 768);
        }
    }

    #[test]
    fn auto_positions_empty_input() {
        assert!(auto_positions(1366, 768, &[]).is_empty());
    }

    #[test]
    fn clamp_keeps_widget_inside_monitor() {
        let m = MonitorGeometry {
            width: 1366,
            height: 768,
            x: 1920,
            y: 1080,
            scale: 1.0,
        };
        // digeser jauh keluar kanan-bawah
        let (x, y) = clamp_slot(99999, 99999, 220, 220, &m);
        assert!(x + 220 <= 1920 + 1366);
        assert!(y + 220 <= 1080 + 768);
        // digeser keluar kiri-atas monitor
        let (x, y) = clamp_slot(-500, -500, 220, 220, &m);
        assert_eq!((x, y), (1920, 1080));
    }
}
