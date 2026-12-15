//! Host widget Fase 2′ (charter §9.5, §10.6–10.7) — perekat Tauri:
//! - jendela WebView per widget aktif, posisi dari `config.json`,
//! - protokol `widget://<id>/<berkas>` dengan batas direktori per widget,
//! - protokol `theme://<nama>/<berkas.css>` untuk variabel tema,
//! - hot reload via file watcher (notify) + debounce,
//! - command IPC widget dengan pengecekan izin manifest (D-04).
//!
//! Semua keputusan murni ada di `raa_core::widgets`; modul ini hanya
//! mengeksekusi. Prinsip isolasi error: satu widget gagal → dicatat,
//! widget lain dan aplikasi tetap berjalan (§10.9).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use raa_core::system::{mpris, stats, MonitorGeometry, SystemStats, WindowProvider};
use raa_core::widgets::lifecycle::WidgetStates;
use raa_core::widgets::{csp, manifest::WidgetManifest, registry, scanner, watcher};

use tauri::http::{HeaderValue, Request, Response, Uri};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

/// Prefix label semua jendela widget — harus cocok dengan `capabilities/widget.json`.
pub const WIDGET_LABEL_PREFIX: &str = "widget-";

/// State host widget yang dipakai protokol, watcher, dan command.
pub struct WidgetHost {
    states: Mutex<WidgetStates>,
    manifests: Mutex<Vec<WidgetManifest>>,
    widgets_root: PathBuf,
    themes_root: PathBuf,
    sys: Mutex<sysinfo::System>,
}

impl WidgetHost {
    pub fn new(widgets_root: PathBuf, themes_root: PathBuf) -> Self {
        let mut sys = sysinfo::System::new();
        stats::prime(&mut sys);
        Self {
            states: Mutex::new(WidgetStates::new()),
            manifests: Mutex::new(Vec::new()),
            widgets_root,
            themes_root,
            sys: Mutex::new(sys),
        }
    }

    fn update_manifests(&self, report: &scanner::ScanReport) {
        for r in &report.rejected {
            tracing::warn!("widget '{}' ditolak: {}", r.folder, r.reason);
        }
        if let Ok(mut m) = self.manifests.lock() {
            *m = report.widgets.clone();
        }
    }

    fn manifest_of(&self, id: &str) -> Option<WidgetManifest> {
        self.manifests
            .lock()
            .ok()
            .and_then(|m| m.iter().find(|w| w.id == id).cloned())
    }

    fn mark(&self, f: impl FnOnce(&mut WidgetStates)) {
        if let Ok(mut s) = self.states.lock() {
            f(&mut s);
        }
    }

    /// Jumlah jendela widget yang benar-benar hidup (untuk Diagnostics).
    pub fn active_widget_count(&self) -> Option<usize> {
        self.states.lock().ok().map(|s| s.active_count())
    }
}

fn label_for(id: &str) -> String {
    format!("{WIDGET_LABEL_PREFIX}{id}")
}

// ---------------------------------------------------------------------------
// Akar konten: mode dev (repo) vs data aplikasi (seed)
// ---------------------------------------------------------------------------

/// Menentukan akar `widgets/` & `themes/`. Mode dev: bila folder data
/// aplikasi belum ada dan sumber repo tersedia, repo dipakai langsung
/// (live) supaya hot reload bekerja saat `cargo run`. Sebaliknya folder
/// sumber disalin sekali ke data aplikasi (instalasi tetap).
pub fn resolve_content_roots(data_dir: &Path) -> (PathBuf, PathBuf) {
    let dev_widgets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../widgets");
    let dev_themes = Path::new(env!("CARGO_MANIFEST_DIR")).join("../themes");
    let app_widgets = data_dir.join("widgets");
    let app_themes = data_dir.join("themes");

    let widgets = live_or_seed(&app_widgets, &dev_widgets, "widgets");
    let themes = live_or_seed(&app_themes, &dev_themes, "themes");
    (widgets, themes)
}

fn live_or_seed(app_root: &Path, dev_root: &Path, what: &str) -> PathBuf {
    let dev_ok = dev_root.is_dir()
        && dev_root
            .read_dir()
            .map(|mut d| d.next().is_some())
            .unwrap_or(false);
    if !app_root.exists() && dev_ok {
        tracing::info!("mode dev: {what} dipakai live dari {}", dev_root.display());
        return dev_root.to_path_buf();
    }
    if let Err(e) = fs::create_dir_all(app_root) {
        tracing::warn!("tidak bisa membuat folder {what} aplikasi: {e}");
        return app_root.to_path_buf();
    }
    if dev_ok {
        if let Ok(entries) = fs::read_dir(dev_root) {
            for entry in entries.filter_map(|e| e.ok()) {
                if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    continue;
                }
                let name = entry.file_name();
                let target = app_root.join(&name);
                if target.exists() {
                    continue; // jangan menimpa milik pengguna
                }
                if let Err(e) = copy_dir_recursive(&entry.path(), &target) {
                    tracing::warn!("gagal seed {}/{name:?}: {e}", app_root.display());
                } else {
                    tracing::info!("seed bawaan: {}/{name:?}", app_root.display());
                }
            }
        }
    }
    app_root.to_path_buf()
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let target = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Protokol widget:// dan theme://
// ---------------------------------------------------------------------------

/// Melayani `widget://<id>/<path>` — HANYA berkas di dalam folder widget itu,
/// hanya ekstensi aman, dengan CSP sesuai izin manifest (D-04).
pub fn serve_widget(host: &WidgetHost, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    match widget_response(host, request.uri()) {
        Ok((bytes, content_type, csp_value)) => response_ok(bytes, content_type, &csp_value),
        Err(reason) => {
            tracing::debug!("widget:// 404 ({}): {}", reason, request.uri());
            not_found()
        }
    }
}

fn widget_response(
    host: &WidgetHost,
    uri: &Uri,
) -> Result<(Vec<u8>, &'static str, String), String> {
    let id = uri.host().ok_or("tanpa host")?;
    if !raa_core::widgets::manifest::is_kebab_case(id) {
        return Err(format!("id '{id}' bukan kebab-case"));
    }
    let manifest = host
        .manifest_of(id)
        .ok_or_else(|| format!("widget '{id}' tidak dikenal"))?;

    let file = clean_relative(uri.path())?;
    let ext = extension_of(&file)?;
    let path = host.widgets_root.join(id).join(&file);

    // Lapis batas direktori: canonicalize lalu pastikan tetap di folder widget.
    let dir = host
        .widgets_root
        .join(id)
        .canonicalize()
        .map_err(|e| format!("folder widget: {e}"))?;
    let path = path
        .canonicalize()
        .map_err(|_| "berkas tidak ada".to_string())?;
    if !path.starts_with(&dir) || path == dir {
        return Err("menembus batas direktori widget".into());
    }

    let bytes = fs::read(&path).map_err(|e| format!("baca: {e}"))?;
    let csp_value = csp::build_widget_csp(&manifest.permissions);
    Ok((bytes, content_type_of(ext), csp_value))
}

/// Melayani `theme://<nama>/<berkas.css>` — hanya `variables.css`/`dock.css`
/// dari folder tema valid (raa_core::widgets::theme).
pub fn serve_theme(host: &WidgetHost, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let uri = request.uri();
    let name = uri.host().unwrap_or_default().to_string();
    let file = uri.path().trim_start_matches('/').to_string();
    match raa_core::widgets::theme::resolve_theme_file(&host.themes_root, &name, &file) {
        Ok(path) => match fs::read(&path) {
            Ok(bytes) => response_ok(bytes, "text/css; charset=utf-8", ""),
            Err(e) => {
                tracing::warn!("theme:// gagal baca {}: {e}", path.display());
                not_found()
            }
        },
        Err(reason) => {
            tracing::debug!("theme:// 404 ({}): {}", reason, uri);
            not_found()
        }
    }
}

/// Path relatif aman: tanpa `..`, tanpa `\`, tanpa `%` (nama berkas widget
/// sengaja dibuat sederhana — ASCII; lihat docs/WIDGETS.md).
fn clean_relative(raw_path: &str) -> Result<String, String> {
    let trimmed = raw_path.trim_start_matches('/');
    if trimmed.is_empty() {
        return Ok("index.html".to_string());
    }
    if trimmed.contains("..") || trimmed.contains('\\') || trimmed.contains('%') {
        return Err("path berbahaya".into());
    }
    Ok(trimmed.to_string())
}

fn extension_of(file: &str) -> Result<&str, String> {
    let ext = file.rsplit('.').next().unwrap_or("");
    const SAFE: &[&str] = &[
        "html", "css", "js", "json", "svg", "png", "jpg", "jpeg", "webp", "gif", "ico", "txt",
        "md", "woff2",
    ];
    if SAFE.contains(&ext) {
        Ok(ext)
    } else {
        Err(format!("ekstensi '.{ext}' tidak dilayani"))
    }
}

fn content_type_of(ext: &str) -> &'static str {
    match ext {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "md" => "text/markdown; charset=utf-8",
        _ => "text/plain; charset=utf-8",
    }
}

fn response_ok(bytes: Vec<u8>, content_type: &str, csp_value: &str) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(200)
        .header(
            "Content-Type",
            HeaderValue::from_str(content_type).expect("content type"),
        )
        // no-cache: hot reload harus selalu melihat isi terbaru (§9.5)
        .header("Cache-Control", "no-cache")
        .header("X-Content-Type-Options", "nosniff");
    if !csp_value.is_empty() {
        builder = builder.header(
            "Content-Security-Policy",
            HeaderValue::from_str(csp_value).expect("csp ascii"),
        );
    }
    builder.body(bytes).expect("respons valid")
}

fn not_found() -> Response<Vec<u8>> {
    Response::builder()
        .status(404)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(Vec::new())
        .expect("respons 404 valid")
}

/// Respons 404 untuk pemanggil protokol di luar handler inti (state belum siap).
pub fn not_found_response() -> Response<Vec<u8>> {
    not_found()
}

// ---------------------------------------------------------------------------
// Jendela per widget
// ---------------------------------------------------------------------------

/// Membuat jendela untuk satu widget aktif. Gagal = Err (caller mencatat,
/// widget lain lanjut — isolasi error §10.9).
pub fn spawn_widget(
    app: &AppHandle,
    host: &WidgetHost,
    resolved: &registry::ResolvedWidget,
    monitor: &MonitorGeometry,
    base_theme: &str,
) -> Result<(), String> {
    let id = resolved.manifest.id.as_str();
    let label = label_for(id);
    close_widget_window(app, id);

    let (x, y) = registry::clamp_slot(
        resolved.x,
        resolved.y,
        resolved.manifest.width,
        resolved.manifest.height,
        monitor,
    );
    let w = resolved.manifest.width as f64 * monitor.scale;
    let h = resolved.manifest.height as f64 * monitor.scale;

    let url = tauri::Url::parse(&format!("widget://{id}/index.html"))
        .map_err(|e| format!("URL widget '{id}': {e}"))?;

    // Payload boot di-inject sebagai JSON string lalu JSON.parse — aman untuk
    // karakter apa pun (nama/deskripsi widget adalah input tidak tepercaya).
    let payload = serde_json::json!({
        "id": id,
        "name": resolved.manifest.name,
        "version": resolved.manifest.version,
        "permissions": resolved.manifest.permissions,
        "config": resolved.config,
        "theme": base_theme,
    });
    let payload_json = serde_json::to_string(&payload.to_string())
        .map_err(|e| format!("serialisasi boot: {e}"))?;
    let init = format!("window.__RAA_WIDGET__ = JSON.parse({payload_json});");

    host.mark(|s| s.mark_pending(id));

    // close() asinkron: label lama bisa masih terdaftar sepersekian detik
    // saat recreate (hot reload manifest / muat ulang tray). Coba lagi
    // sekali setelah jeda singkat sebelum menyerah — isolasi error tetap.
    let mut last_err = None;
    for attempt in 0..2 {
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(150));
        }
        let builder = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(url.clone()))
            .inner_size(w, h)
            .position(f64::from(x), f64::from(y))
            .decorations(false)
            .transparent(true)
            .resizable(false)
            .skip_taskbar(true)
            .visible(true)
            .always_on_top(true)
            .initialization_script(init.as_str());

        match builder.build() {
            Ok(window) => {
                host.mark(|s| s.mark_active(id));
                tracing::info!(
                    "jendela widget '{id}' dibuat ({}x{} @ ({x},{y}))",
                    w as u32,
                    h as u32
                );
                let _ = window.set_focus();
                return Ok(());
            }
            Err(e) => {
                last_err = Some(format!("jendela widget '{id}': {e}"));
                if format!("{e}").contains("already exists") {
                    continue; // tunggu close() selesai, lalu coba lagi
                }
                break; // error lain — tidak ada gunanya retry
            }
        }
    }

    let err = last_err.unwrap_or_else(|| format!("jendela widget '{id}' gagal"));
    host.mark(|s| s.mark_failed(id, format!("gagal membuat jendela: {err}")));
    tracing::error!("widget '{id}' gagal: {err} — widget lain dilanjutkan");
    Err(err)
}

fn close_widget_window(app: &AppHandle, id: &str) {
    if let Some(win) = app.get_webview_window(&label_for(id)) {
        let _ = win.close();
    }
}

/// Menutup semua jendela widget (dipakai sebelum muat ulang penuh).
pub fn close_all_widget_windows(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(WIDGET_LABEL_PREFIX) {
            let _ = window.close();
        }
    }
}

/// Alur lengkap: pindai → auto-slot (tulis config bila ada widget baru) →
/// resolve → spawn satu per satu (yang gagal dilanjutkan). Mengembalikan
/// jumlah jendela widget aktif.
pub fn refresh_all_widgets(app: &AppHandle) -> usize {
    let Some(host) = app.try_state::<WidgetHost>() else {
        return 0;
    };
    let report = scanner::scan_dir(&host.widgets_root);
    host.update_manifests(&report);
    for m in &report.widgets {
        tracing::debug!("widget terpindai: {} v{}", m.id, m.version);
    }
    if !report.skipped.is_empty() {
        tracing::debug!(
            "folder widget dikecualikan (reservasi): {:?}",
            report.skipped
        );
    }

    let monitor = shell_monitor(app);
    // Auto-slot: widget valid tanpa slot → slot aktif + posisi default +
    // ditulis balik ke config.json (janji "tambah folder = tampil").
    let added = auto_slot_new_widgets(app, &report, &monitor);

    let base_theme = app
        .try_state::<crate::ShellState>()
        .and_then(|s| s.config.lock().ok().map(|c| c.theme.clone()))
        .unwrap_or_else(|| "default".to_string());

    let slots = app
        .try_state::<crate::ShellState>()
        .and_then(|s| s.config.lock().ok().map(|c| c.widgets.clone()))
        .unwrap_or_default();
    let resolution = registry::resolve_slots(&slots, &report);
    for w in &resolution.warnings {
        tracing::warn!("slot widget: {w}");
    }

    let enabled: Vec<&str> = resolution
        .widgets
        .iter()
        .map(|r| r.manifest.id.as_str())
        .collect();
    for slot in &slots {
        if !slot.enabled && report.find(&slot.id).is_some() {
            host.mark(|s| s.mark_disabled(&slot.id));
        }
    }
    for resolved in &resolution.widgets {
        let _ = spawn_widget(app, &host, resolved, &monitor, &base_theme);
    }

    let active = host.states.lock().map(|s| s.active_count()).unwrap_or(0);
    tracing::info!(
        "widget aktif: {active} (diaktifkan: {:?}, auto-slot baru: {:?}, ditolak: {}, di-skip: {})",
        enabled,
        added,
        report.rejected.len(),
        report.skipped.len()
    );
    active
}

fn auto_slot_new_widgets(
    app: &AppHandle,
    report: &scanner::ScanReport,
    monitor: &MonitorGeometry,
) -> Vec<String> {
    let Some(shell) = app.try_state::<crate::ShellState>() else {
        return Vec::new();
    };
    let Ok(mut cfg) = shell.config.lock() else {
        return Vec::new();
    };
    let added = registry::assign_missing_slots(&mut cfg.widgets, report, monitor);
    if added.is_empty() {
        return added;
    }
    match raa_core::config::write(&shell.config_path, &cfg) {
        Ok(()) => tracing::info!(
            "auto-slot untuk widget baru: {:?} (tertulis ke config.json)",
            added
        ),
        Err(e) => tracing::warn!(
            "auto-slot {} tidak bisa ditulis ke config: {e}",
            added.join(", ")
        ),
    }
    added
}

fn shell_monitor(app: &AppHandle) -> MonitorGeometry {
    app.try_state::<crate::ShellState>()
        .and_then(|s| s.provider.as_ref().and_then(|p| p.primary_monitor()))
        .unwrap_or(MonitorGeometry {
            width: 1366,
            height: 768,
            x: 0,
            y: 0,
            scale: 1.0,
        })
}

// ---------------------------------------------------------------------------
// Hot reload (file watcher)
// ---------------------------------------------------------------------------

/// Menjalankan thread watcher untuk kedua akar konten. Kegagalan watcher
/// hanya mematikan hot reload — aplikasi tetap berjalan.
pub fn start_watcher(app: AppHandle, widgets_root: PathBuf, themes_root: PathBuf) {
    std::thread::spawn(move || {
        let (tx, rx) = std::sync::mpsc::channel::<notify::Result<notify::Event>>();
        let mut watcher = match notify::recommended_watcher(tx) {
            Ok(w) => w,
            Err(e) => {
                tracing::warn!("file watcher gagal dimulai ({e}) — hot reload mati");
                return;
            }
        };
        use notify::Watcher as _;
        if let Err(e) = watcher.watch(&widgets_root, notify::RecursiveMode::Recursive) {
            tracing::warn!("watcher widgets/ gagal: {e}");
        }
        if let Err(e) = watcher.watch(&themes_root, notify::RecursiveMode::Recursive) {
            tracing::warn!("watcher themes/ gagal: {e}");
        }
        tracing::info!(
            "hot reload aktif: {} + {} (debounce {} ms)",
            widgets_root.display(),
            themes_root.display(),
            watcher::DEBOUNCE_MS
        );

        loop {
            // Kumpulkan satu batch; batch dianggap selesai bila hening
            // DEBOUNCE_MS — pola debounce D-14 diterapkan ke file event.
            match rx.recv() {
                Ok(Ok(event)) => {
                    // HANYA perubahan nyata: Modify/Create/Remove. Event
                    // `Access` (open/close) adalah BACA — melayani aset
                    // widget:// dan theme:// sendiri memicu event baca; bila
                    // ikut ditindak, terbentuk loop umpan balik tanpa henti
                    // (reload → baca → event → reload). Baca bukan perubahan.
                    if matches!(event.kind, notify::EventKind::Access(_)) {
                        continue;
                    }
                    tracing::debug!("watcher event perubahan: {:?}", event.paths);
                    let mut paths: Vec<PathBuf> = event.paths;
                    loop {
                        match rx.recv_timeout(Duration::from_millis(watcher::DEBOUNCE_MS)) {
                            Ok(Ok(ev)) => {
                                if !matches!(ev.kind, notify::EventKind::Access(_)) {
                                    paths.extend(ev.paths);
                                }
                            }
                            Ok(Err(e)) => tracing::debug!("event watcher error: {e}"),
                            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => break,
                            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                        }
                    }
                    let plan = watcher::classify_changes(paths.iter(), &widgets_root, &themes_root);
                    apply_change_plan(&app, &plan);
                }
                Ok(Err(e)) => tracing::debug!("event watcher error: {e}"),
                Err(_) => return, // channel tertutup = aplikasi keluar
            }
        }
    });
}

fn apply_change_plan(app: &AppHandle, plan: &watcher::ChangePlan) {
    if plan.theme_changed {
        let theme = app
            .try_state::<crate::ShellState>()
            .and_then(|s| s.config.lock().ok().map(|c| c.theme.clone()))
            .unwrap_or_else(|| "default".to_string());
        tracing::info!("tema berubah — memperingatkan semua jendela");
        let _ = app.emit("theme:changed", serde_json::json!({ "theme": theme }));
    }

    let Some(host) = app.try_state::<WidgetHost>() else {
        return;
    };
    for (id, manifest_changed) in &plan.widgets {
        if id.starts_with('_') {
            continue; // folder reservasi (_template) tidak pernah dijendela-kan
        }
        let report = scanner::scan_dir(&host.widgets_root);
        host.update_manifests(&report);

        // Manifest jadi tidak valid / folder dihapus → tutup jendela.
        if report.find(id).is_none() {
            if app.get_webview_window(&label_for(id)).is_some() {
                tracing::warn!("widget '{id}' tidak valid lagi — jendela ditutup");
                close_widget_window(app, id);
                host.mark(|s| s.mark_failed(id, "manifest tidak valid setelah perubahan"));
            }
            continue;
        }

        if *manifest_changed {
            tracing::info!("manifest widget '{id}' berubah — recreate jendela");
            refresh_all_widgets(app);
            return; // refresh penuh sudah menangani semua widget
        }

        if app.get_webview_window(&label_for(id)).is_some() {
            tracing::info!("konten widget '{id}' berubah — reload halaman");
            if let Some(win) = app.get_webview_window(&label_for(id)) {
                if let Err(e) = win.eval("location.reload()") {
                    tracing::warn!("reload widget '{id}' gagal: {e}");
                }
            }
        } else {
            // Widget baru di-drop tanpa restart: janji "tambah folder = tampil".
            tracing::info!("widget '{id}' terdeteksi — muat tanpa restart");
            refresh_all_widgets(app);
            return;
        }
    }
}

// ---------------------------------------------------------------------------
// Command IPC widget (izin per manifest — D-04)
// ---------------------------------------------------------------------------

/// CPU/RAM — hanya widget ber-izin `system:read`.
#[tauri::command]
pub fn widget_system_stats(
    app: AppHandle,
    window: tauri::WebviewWindow,
) -> Result<SystemStats, String> {
    let id = require_widget_permission(
        &app,
        &window,
        raa_core::ipc::widget_commands::SYSTEM_STATS,
        "system:read",
    )?;
    tracing::trace!("widget '{id}' membaca statistik sistem");
    let host = app.state::<WidgetHost>();
    let mut sys = host.sys.lock().map_err(|e| format!("state lock: {e}"))?;
    Ok(stats::refresh(&mut sys))
}

/// MPRIS read-only — hanya widget ber-izin `mpris:read`.
#[tauri::command]
pub async fn widget_mpris_state(
    app: AppHandle,
    window: tauri::WebviewWindow,
) -> Result<mpris::MprisState, String> {
    require_widget_permission(
        &app,
        &window,
        raa_core::ipc::widget_commands::MPRIS_STATE,
        "mpris:read",
    )?;
    // D-Bus blocking dijalankan di thread pool agar tidak mengunci IPC.
    tauri::async_runtime::spawn_blocking(mpris::query_mpris)
        .await
        .map_err(|e| format!("task: {e}"))
}

fn require_widget_permission(
    app: &AppHandle,
    window: &tauri::WebviewWindow,
    command: &str,
    needed_permission: &str,
) -> Result<String, String> {
    let Some(id) = raa_core::ipc::widget_id_from_label(window.label()) else {
        tracing::warn!(
            "command '{command}' dari jendela non-widget '{}' ditolak",
            window.label()
        );
        return Err("command ini hanya untuk jendela widget".into());
    };
    let host = app.state::<WidgetHost>();
    let Some(m) = host.manifest_of(id) else {
        return Err(format!("widget '{id}' tidak dikenal"));
    };
    if !raa_core::ipc::widget_permits(&m.permissions, command) {
        tracing::warn!(
            "widget '{id}' memanggil '{command}' tanpa izin '{needed_permission}' — ditolak & dicatat"
        );
        return Err(format!("izin '{needed_permission}' diperlukan"));
    }
    Ok(id.to_string())
}

// ---------------------------------------------------------------------------
// Test integrasi host — protokol + parsing (bagian jendela diverifikasi
// smoke test sandbox + uji manual mesin target).
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_relative_rejects_traversal_and_percent() {
        assert!(clean_relative("/index.html").is_ok());
        assert_eq!(clean_relative("/").unwrap(), "index.html");
        assert!(clean_relative("/../etc/passwd").is_err());
        assert!(clean_relative("/a/../../b").is_err());
        assert!(clean_relative("/100%20pct").is_err());
        assert!(clean_relative("/a\\b").is_err());
    }

    #[test]
    fn extension_allowlist_blocks_executables() {
        assert_eq!(extension_of("index.html").unwrap(), "html");
        assert_eq!(extension_of("x.woff2").unwrap(), "woff2");
        assert!(extension_of("program.sh").is_err());
        assert!(extension_of("lib.so").is_err());
        assert!(extension_of("noext").is_err());
    }

    #[test]
    fn serve_widget_rejects_unknown_widget_and_outside_files() {
        let dir = tempfile::tempdir().unwrap();
        let widgets = dir.path().join("widgets");
        std::fs::create_dir_all(widgets.join("jam-analog")).unwrap();
        std::fs::write(
            widgets.join("jam-analog/widget.json"),
            r#"{"id":"jam-analog","name":"Jam","version":"1","width":100,"height":100}"#,
        )
        .unwrap();
        std::fs::write(widgets.join("jam-analog/index.html"), "<p>ok</p>").unwrap();
        let host = WidgetHost::new(widgets.clone(), dir.path().join("themes"));
        let report = scanner::scan_dir(&host.widgets_root);
        host.update_manifests(&report);

        // widget dikenal → index.html terlayani dengan CSP
        let uri: Uri = "widget://jam-analog/index.html".parse().unwrap();
        let (bytes, ct, csp_value) = widget_response(&host, &uri).unwrap();
        assert!(String::from_utf8(bytes).unwrap().contains("ok"));
        assert_eq!(ct, "text/html; charset=utf-8");
        assert!(csp_value.contains("default-src 'none'"));

        // widget tak dikenal → Err
        let uri: Uri = "widget://bukan-widget/index.html".parse().unwrap();
        assert!(widget_response(&host, &uri).is_err());

        // berkas di luar folder widget (traversal) → Err
        std::fs::write(dir.path().join("rahasia.txt"), "x").unwrap();
        // URL parser mungkin menormalkan; bila lolos, handler wajib menolak.
        if let Ok(uri) = "widget://jam-analog/../../rahasia.txt".parse::<Uri>() {
            assert!(widget_response(&host, &uri).is_err());
        }

        // host non-kebab → Err
        let uri: Uri = "widget://Jam-Analog/index.html".parse().unwrap();
        assert!(widget_response(&host, &uri).is_err());
    }

    #[test]
    fn serve_theme_only_known_css() {
        let dir = tempfile::tempdir().unwrap();
        let themes = dir.path().join("themes");
        std::fs::create_dir_all(themes.join("default")).unwrap();
        std::fs::write(themes.join("default/variables.css"), ":root{}").unwrap();
        let host = WidgetHost::new(dir.path().join("widgets"), themes);

        let req = make_request("theme://default/variables.css");
        let resp = serve_theme(&host, &req);
        assert_eq!(resp.status(), 200);
        assert!(resp
            .headers()
            .get("Content-Type")
            .and_then(|v| v.to_str().ok())
            .unwrap()
            .contains("text/css"));

        let req = make_request("theme://default/secret.txt");
        assert_eq!(serve_theme(&host, &req).status(), 404);
        let req = make_request("theme://../config.json");
        assert_eq!(serve_theme(&host, &req).status(), 404);
    }

    fn make_request(uri: &str) -> Request<Vec<u8>> {
        let uri: Uri = uri.parse().unwrap();
        Request::builder()
            .method("GET")
            .uri(uri)
            .body(Vec::new())
            .unwrap()
    }

    #[test]
    fn widget_boot_payload_is_parseable_json() {
        // Pola inject yang dipakai spawn_widget harus menghasilkan JS valid.
        let payload = serde_json::json!({
            "id": "jam\"; alert(1); \"",  // kutipan jahat di nama
            "config": {"city": "Batam"},
            "theme": "default",
        });
        let json = serde_json::to_string(&payload.to_string()).unwrap();
        let init = format!("window.__RAA_WIDGET__ = JSON.parse({json});");
        assert!(init.contains("JSON.parse"));
        // payload.to_string() menghasilkan JSON string literal yang benar
        let round: String = serde_json::from_str(&json).unwrap();
        assert!(round.contains("alert(1)"));
    }

    #[test]
    fn live_or_seed_uses_dev_folder_when_app_dir_missing() {
        let tmp = tempfile::tempdir().unwrap();
        let dev = tmp.path().join("dev-widgets");
        std::fs::create_dir_all(&dev).unwrap();
        std::fs::write(dev.join("x.txt"), "y").unwrap();
        let app_root = tmp.path().join("app-widgets");
        assert!(!app_root.exists());

        let chosen = live_or_seed(&app_root, &dev, "widgets");
        assert_eq!(chosen, dev, "mode dev harus live dari repo");
    }

    #[test]
    fn live_or_seed_copies_once_without_overwriting() {
        let tmp = tempfile::tempdir().unwrap();
        let dev = tmp.path().join("dev");
        std::fs::create_dir_all(dev.join("alpha")).unwrap();
        std::fs::write(dev.join("alpha/widget.json"), "asli").unwrap();
        let app_root = tmp.path().join("app");
        std::fs::create_dir_all(app_root.join("alpha")).unwrap();
        std::fs::write(app_root.join("alpha/widget.json"), "milik pengguna").unwrap();

        let chosen = live_or_seed(&app_root, &dev, "widgets");
        assert_eq!(chosen, app_root);
        let content = std::fs::read_to_string(app_root.join("alpha/widget.json")).unwrap();
        assert_eq!(content, "milik pengguna", "seed tidak boleh menimpa");
    }
}
