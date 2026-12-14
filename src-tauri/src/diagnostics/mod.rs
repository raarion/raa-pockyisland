//! Diagnostics (charter D-11, §10.10): a snapshot of everything support
//! needs — app version, environment, compositor state, config outcome,
//! active widget count, and the last log lines.

pub mod log;

use serde::Serialize;

use crate::config::LoadOutcome;
use crate::system::{EnvironmentSnapshot, WindowProvider};

/// What the Diagnostics page renders. Serializable over IPC as one command
/// result (`diagnostics:snapshot`), so the frontend never needs raw access.
#[derive(Debug, Clone, Serialize)]
pub struct DiagnosticsSnapshot {
    pub app_version: String,
    pub config_version: u32,
    pub config_outcome: String,
    pub environment: EnvironmentSnapshot,
    pub active_widgets: usize,
    pub log_file: Option<String>,
    /// Human-readable tail of the log (bounded, no giant payloads over IPC).
    pub recent_log_lines: Vec<String>,
}

/// Builds the snapshot from the pieces the app already holds.
/// Pure assembly — everything IO-ish is passed in, so it is unit-testable.
pub fn build_snapshot(
    app_version: impl Into<String>,
    config_version: u32,
    outcome: &LoadOutcome,
    environment: &EnvironmentSnapshot,
    active_widgets: usize,
    log_file: Option<&str>,
    recent_log_lines: Vec<String>,
) -> DiagnosticsSnapshot {
    DiagnosticsSnapshot {
        app_version: app_version.into(),
        config_version,
        config_outcome: describe_outcome(outcome),
        environment: environment.clone(),
        active_widgets,
        log_file: log_file.map(str::to_string),
        recent_log_lines,
    }
}

fn describe_outcome(outcome: &LoadOutcome) -> String {
    match outcome {
        LoadOutcome::CreatedDefault => {
            "config baru: belum ada berkas, memakai default aman".to_string()
        }
        LoadOutcome::LoadedCurrent => "config dimuat pada versi terkini".to_string(),
        LoadOutcome::Migrated { from_version } => {
            format!("config dimigrasi dari versi {from_version} ke versi terkini (backup dibuat)")
        }
        LoadOutcome::RecoveredFromBroken { reason } => {
            format!("config rusak ({reason}) — diarsipkan, memakai default aman")
        }
    }
}

/// Reads the last `max_lines` lines of a log file without loading it all.
pub fn tail_log_lines(path: &std::path::Path, max_lines: usize) -> Vec<String> {
    use std::io::{BufRead, Read, Seek, SeekFrom};
    let Ok(file) = std::fs::File::open(path) else {
        return Vec::new();
    };
    let mut reader = std::io::BufReader::new(file);
    // Jump to the end, then walk backwards in chunks collecting line starts.
    let size = reader.seek(SeekFrom::End(0)).unwrap_or(0);
    let mut pos = size;
    let mut chunk = vec![0u8; 8192];
    let mut line_breaks: Vec<u64> = Vec::new();
    'outer: while pos > 0 {
        let len = chunk.len().min(pos as usize);
        pos -= len as u64;
        reader.seek(SeekFrom::Start(pos)).ok();
        if reader.read_exact(&mut chunk[..len]).is_err() {
            break;
        }
        for (i, &b) in chunk[..len].iter().enumerate().rev() {
            if b == b'\n' {
                let abs = pos + i as u64;
                if abs < size {
                    line_breaks.push(abs + 1);
                    if line_breaks.len() > max_lines {
                        break 'outer;
                    }
                }
            }
        }
    }
    let start = line_breaks.last().copied().unwrap_or(0);
    reader.seek(SeekFrom::Start(start)).ok();
    let mut out = Vec::new();
    for line in reader.lines() {
        match line {
            Ok(l) if !l.trim().is_empty() => out.push(l),
            _ => {}
        }
    }
    if out.len() > max_lines {
        out = out.split_off(out.len() - max_lines);
    }
    out
}

/// Convenience used by main: environment snapshot via the provider.
pub fn environment_of(provider: &dyn WindowProvider) -> EnvironmentSnapshot {
    provider.snapshot()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::{CompositorState, MonitorGeometry};

    fn env_fixture() -> EnvironmentSnapshot {
        EnvironmentSnapshot {
            session_type: "x11".into(),
            display: ":0.0".into(),
            compositor: CompositorState::Active {
                owner_window: 0x800336,
            },
            primary_monitor: Some(MonitorGeometry {
                width: 1366,
                height: 768,
                x: 0,
                y: 0,
                scale: 1.0,
            }),
        }
    }

    #[test]
    fn snapshot_describes_each_config_outcome() {
        let cases = [
            (LoadOutcome::CreatedDefault, "default aman"),
            (LoadOutcome::LoadedCurrent, "versi terkini"),
            (
                LoadOutcome::Migrated { from_version: 1 },
                "dimigrasi dari versi 1",
            ),
            (
                LoadOutcome::RecoveredFromBroken {
                    reason: "bad json".into(),
                },
                "config rusak",
            ),
        ];
        for (outcome, needle) in cases {
            let snap = build_snapshot("0.1.0", 1, &outcome, &env_fixture(), 0, None, Vec::new());
            assert!(
                snap.config_outcome.contains(needle),
                "{:?} → {} (harus memuat '{}')",
                outcome,
                snap.config_outcome,
                needle
            );
        }
    }

    #[test]
    fn snapshot_carries_environment_and_widget_count() {
        let snap = build_snapshot(
            "0.1.0",
            1,
            &LoadOutcome::LoadedCurrent,
            &env_fixture(),
            5,
            Some("/tmp/x/raa.log"),
            vec!["line1".into()],
        );
        assert_eq!(snap.active_widgets, 5);
        assert_eq!(snap.log_file.as_deref(), Some("/tmp/x/raa.log"));
        assert_eq!(snap.recent_log_lines, vec!["line1".to_string()]);
        let json = serde_json::to_value(&snap).unwrap();
        let compositor = &json["environment"]["compositor"]["active"]["owner_window"];
        assert_eq!(
            compositor,
            &serde_json::json!(0x800336),
            "compositor: {compositor}"
        );
    }

    #[test]
    fn tail_reads_last_lines_only() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("app.log");
        let body: String = (0..=50).map(|i| format!("{i}\n")).collect();
        std::fs::write(&p, body).unwrap();
        let lines = tail_log_lines(&p, 3);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines.last().unwrap(), "50");
        assert_eq!(lines[0], "48");
    }

    #[test]
    fn tail_of_missing_file_is_empty() {
        assert!(tail_log_lines(std::path::Path::new("/nope/none.log"), 10).is_empty());
    }
}
