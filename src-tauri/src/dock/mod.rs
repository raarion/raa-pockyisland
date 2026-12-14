//! Dock domain logic (charter §9.3). Phase 1 ships the **merge of pinned +
//! running apps** — the pure core that keeps the Dock free of duplicates
//! (risk table §13: "Duplikasi pinned + running"). Icon/X11 work is Phase 4–5.

use serde::Serialize;

/// One entry the Dock renders: a pinned app, a running app, or both merged.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DockEntry {
    /// Desktop-entry id, e.g. `firefox.desktop` (or StartupWMClass match).
    pub app_id: String,
    pub pinned: bool,
    pub running: bool,
    /// Number of open windows for this app (grouping, §9.3).
    pub window_count: u32,
}

/// Merges pinned ids with the running-window list:
/// a running app that is pinned collapses into one entry; a running app that
/// is not pinned appears with `pinned=false`; a pinned app that is not
/// running appears with `running=false`. No duplicates, ever.
/// Pinned order is preserved first, then running-only apps in given order.
pub fn merge_entries(pinned: &[String], running: &[(String, u32)]) -> Vec<DockEntry> {
    let mut entries: Vec<DockEntry> = pinned
        .iter()
        .map(|id| DockEntry {
            app_id: id.clone(),
            pinned: true,
            running: false,
            window_count: 0,
        })
        .collect();

    for (app_id, count) in running {
        match entries.iter_mut().find(|e| &e.app_id == app_id) {
            Some(e) => {
                e.running = true;
                e.window_count = *count;
            }
            None => entries.push(DockEntry {
                app_id: app_id.clone(),
                pinned: false,
                running: true,
                window_count: *count,
            }),
        }
    }
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_and_running_merge_without_duplicates() {
        let pinned = vec!["firefox.desktop".into(), "thunar.desktop".into()];
        let running = vec![
            ("firefox.desktop".to_string(), 3),
            ("mousepad.desktop".to_string(), 1),
        ];
        let entries = merge_entries(&pinned, &running);

        let ff = entries
            .iter()
            .find(|e| e.app_id == "firefox.desktop")
            .unwrap();
        assert!(ff.pinned && ff.running && ff.window_count == 3);

        let th = entries
            .iter()
            .find(|e| e.app_id == "thunar.desktop")
            .unwrap();
        assert!(th.pinned && !th.running);

        let mp = entries
            .iter()
            .find(|e| e.app_id == "mousepad.desktop")
            .unwrap();
        assert!(!mp.pinned && mp.running);

        // No duplicate app_ids.
        let ids: Vec<&str> = entries.iter().map(|e| e.app_id.as_str()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(ids.len(), sorted.len(), "tidak boleh ada duplikat");
    }

    #[test]
    fn pinned_order_is_preserved_first() {
        let pinned = vec!["b.desktop".into(), "a.desktop".into()];
        let running = vec![("c.desktop".to_string(), 1)];
        let entries = merge_entries(&pinned, &running);
        let ids: Vec<String> = entries.into_iter().map(|e| e.app_id).collect();
        assert_eq!(ids, vec!["b.desktop", "a.desktop", "c.desktop"]);
    }

    #[test]
    fn empty_inputs_yield_empty_dock() {
        assert!(merge_entries(&[], &[]).is_empty());
    }
}
