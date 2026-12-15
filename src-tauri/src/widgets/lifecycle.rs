//! Lifecycle widget (charter §10.7): `init → render → update → dispose`,
//! dengan **isolasi error** — widget gagal dimatikan dan dicatat, widget
//! lain dan aplikasi tetap berjalan. Ini kontrak murninya; shell yang
//! memanggil (spawn window gagal → `Failed`, sukses → `Active`).

use std::collections::BTreeMap;

use serde::Serialize;

/// Status satu widget yang dikelola host.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WidgetStatus {
    /// Sudah dikenali, belum/akan di-render.
    Pending,
    /// Jendela WebView hidup.
    Active,
    /// Gagal — alasan tercatat, widget dimatikan (isolasi error).
    Failed { reason: String },
    /// Dimatikan lewat config (`enabled: false`).
    Disabled,
}

/// Peta id → status. `Default` = semua unknown (`Disabled`) — widget yang
/// tidak dikelola tidak dianggap aktif.
#[derive(Debug, Clone, Default)]
pub struct WidgetStates {
    inner: BTreeMap<String, WidgetStatus>,
}

impl WidgetStates {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, id: &str, status: WidgetStatus) {
        self.inner.insert(id.to_string(), status);
    }

    pub fn mark_pending(&mut self, id: &str) {
        self.record(id, WidgetStatus::Pending);
    }

    pub fn mark_active(&mut self, id: &str) {
        self.record(id, WidgetStatus::Active);
    }

    pub fn mark_failed(&mut self, id: &str, reason: impl Into<String>) {
        self.record(
            id,
            WidgetStatus::Failed {
                reason: reason.into(),
            },
        );
    }

    pub fn mark_disabled(&mut self, id: &str) {
        self.record(id, WidgetStatus::Disabled);
    }

    /// Status widget; id tak dikenal dianggap `Disabled` (bukan `Active` —
    /// deny-by-default juga untuk status).
    pub fn get(&self, id: &str) -> WidgetStatus {
        self.inner
            .get(id)
            .cloned()
            .unwrap_or(WidgetStatus::Disabled)
    }

    /// Ringkasan untuk log/Diagnostics: (aktif, gagal, mati).
    pub fn summary(&self) -> (usize, usize, usize) {
        let mut active = 0;
        let mut failed = 0;
        let mut disabled = 0;
        for s in self.inner.values() {
            match s {
                WidgetStatus::Active => active += 1,
                WidgetStatus::Failed { .. } => failed += 1,
                WidgetStatus::Pending | WidgetStatus::Disabled => disabled += 1,
            }
        }
        (active, failed, disabled)
    }

    /// Jumlah jendela widget yang benar-benar hidup.
    pub fn active_count(&self) -> usize {
        self.inner
            .values()
            .filter(|s| **s == WidgetStatus::Active)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_widget_starts_pending_then_active() {
        let mut s = WidgetStates::new();
        s.mark_pending("jam-analog");
        assert_eq!(s.get("jam-analog"), WidgetStatus::Pending);
        s.mark_active("jam-analog");
        assert_eq!(s.get("jam-analog"), WidgetStatus::Active);
    }

    #[test]
    fn failed_widget_is_isolated_not_fatal() {
        let mut s = WidgetStates::new();
        s.mark_active("jam-analog");
        s.mark_failed("cuaca", "gagal membuat jendela");
        // widget lain tetap aktif, yang gagal tercatat
        assert_eq!(s.get("jam-analog"), WidgetStatus::Active);
        match s.get("cuaca") {
            WidgetStatus::Failed { reason } => assert!(reason.contains("jendela")),
            other => panic!("status salah: {other:?}"),
        }
        assert_eq!(s.summary(), (1, 1, 0));
    }

    #[test]
    fn unknown_id_counts_as_disabled() {
        let s = WidgetStates::new();
        assert_eq!(s.get("tidak-ada"), WidgetStatus::Disabled);
        assert_eq!(s.active_count(), 0);
        assert_eq!(s.summary(), (0, 0, 0));
    }

    #[test]
    fn disabled_via_config_is_not_failed() {
        let mut s = WidgetStates::new();
        s.mark_disabled("cuaca");
        assert_eq!(s.get("cuaca"), WidgetStatus::Disabled);
        assert_eq!(s.summary(), (0, 0, 1));
    }
}
