//! Structured logging setup (charter D-11, §10.10).
//!
//! `tracing` is used (not println) with a rolling-file sink in the app data
//! directory plus a stdout echo in dev builds. Everything the Diagnostics
//! page shows comes from the same pipeline.

use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;

/// Must be kept alive for the process lifetime, otherwise the file writer
/// drops its background thread and lines get lost.
/// (That's why [`init`] returns the guard.)
/// Wrapper type: keeps the appender thread alive; the field itself is only
/// read when dropped (by design of non_blocking guards).
#[must_use = "Guard harus disimpan agar log tetap ditulis"]
pub struct LogGuard(#[allow(dead_code)] WorkerGuard);

impl std::fmt::Debug for LogGuard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LogGuard")
    }
}

/// The directory that received the log file; Diagnostics shows this path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogPaths {
    pub dir: std::path::PathBuf,
    pub file: std::path::PathBuf,
}

/// Initialises the global `tracing` subscriber.
///
/// * `log_dir` — target directory (created if missing), typically the Tauri
///   app-data dir.
/// * `verbose` — adds `debug` level; otherwise `info` unless `RUST_LOG`
///   overrides (EnvFilter has precedence, so ops can debug a user machine).
pub fn init(log_dir: &Path, verbose: bool) -> Option<LogGuard> {
    if std::env::var_os("RUST_LOG").is_none() {
        let level = if verbose { "debug" } else { "info" };
        // Safe: set_var before any thread reads RUST_LOG (subscriber init).
        std::env::set_var("RUST_LOG", level);
    }
    let filter = EnvFilter::from_default_env();

    let (file_writer, guard) = {
        let appender = tracing_appender::rolling::daily(log_dir, "raa-pockyisland.log");
        let (nb, g) = tracing_appender::non_blocking(appender);
        (nb, g)
    };

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(file_writer)
        .with_target(false)
        .with_thread_ids(false)
        .init();

    Some(LogGuard(guard))
}

impl LogGuard {
    /// Path of the log file today (daily rotation appends a date suffix).
    pub fn paths(&self, log_dir: &Path) -> LogPaths {
        // The appender rotates daily; expose the dir and canonical name.
        LogPaths {
            dir: log_dir.to_path_buf(),
            file: log_dir.join("raa-pockyisland.log"),
        }
    }
}
