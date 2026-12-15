//! Raa-PockyIsland — Tauri v2 shell.
//!
//! Phase 1 (§11): struktur, config ter-versi, logging, jendela per-peran,
//! tray PoKo, shortcut, autostart, ACL dua lapis.
//! Fase 2′ (§11): widget engine — jendela per widget via protokol `widget://`,
//! tema via `theme://`, hot reload watcher, izin per manifest (D-04/D-05).
//!
//! NOT in this phase (scope freeze D-12): PoKo states (Fase 3′), Dock contents
//! (Fase 4′–5′), settings widget-toggle UI (Fase 4′).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod widget_host;

use std::sync::Mutex;

use raa_core::config::{self, Config, LoadOutcome};
use raa_core::diagnostics::{build_snapshot, tail_log_lines};
use raa_core::system::x11::X11WindowProvider;
use raa_core::system::{CompositorState, WindowProvider};
use raa_core::windows::{place_role, WindowRole};

use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::TrayIconBuilder;
use tauri::AppHandle;
use tauri::Manager;
use tauri::WebviewUrl;
use tauri::WebviewWindowBuilder;
use tauri_plugin_autostart::AutoLaunchManager;
use tauri_plugin_positioner::WindowExt;

/// App state shared across commands (single-instance semantics are Phase 11).
pub struct ShellState {
    pub config: Mutex<Config>,
    pub config_outcome: LoadOutcome,
    pub config_path: std::path::PathBuf,
    pub provider: Option<X11WindowProvider>,
    /// Log file (today's) for Diagnostics.
    pub log_file: Option<std::path::PathBuf>,
}

impl ShellState {
    fn environment_snapshot(&self) -> raa_core::system::EnvironmentSnapshot {
        match &self.provider {
            Some(p) => p.snapshot(),
            None => raa_core::system::EnvironmentSnapshot {
                session_type: std::env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unset".into()),
                display: std::env::var("DISPLAY").unwrap_or_else(|_| "unset".into()),
                compositor: CompositorState::Unknown,
                primary_monitor: None,
            },
        }
    }
}

#[tauri::command]
fn config_get(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, ShellState>,
) -> Result<Config, String> {
    // Lapis kedua ACL (D-04) — jendela widget hanya boleh data miliknya
    // lewat __RAA_WIDGET__, bukan seluruh config.
    raa_core::ipc::check_caller(window.label(), raa_core::ipc::commands::CONFIG_GET)?;
    state
        .config
        .lock()
        .map(|c| c.clone())
        .map_err(|e| format!("state lock: {e}"))
}

/// The ONLY window allowed to call this is `settings` (capability file +
/// in-backend double check — defense in depth, D-04).
#[tauri::command]
fn config_save(
    app: AppHandle,
    window: tauri::WebviewWindow,
    new_config: Config,
) -> Result<(), String> {
    if window.label() != "settings" {
        tracing::warn!(
            "config_save ditolak dari jendela '{}' — pelanggaran ACL dicatat",
            window.label()
        );
        return Err("hanya jendela settings yang boleh menulis config".into());
    }
    let state = app.state::<ShellState>();
    let path = state.config_path.clone();
    config::write(&path, &new_config).map_err(|e| e.to_string())?;
    *state
        .config
        .lock()
        .map_err(|e| format!("state lock: {e}"))? = new_config;
    tracing::info!("config ditulis ulang oleh settings");
    Ok(())
}

#[tauri::command]
fn diagnostics_snapshot(
    app: AppHandle,
    window: tauri::WebviewWindow,
    state: tauri::State<'_, ShellState>,
) -> Result<serde_json::Value, String> {
    raa_core::ipc::check_caller(
        window.label(),
        raa_core::ipc::commands::DIAGNOSTICS_SNAPSHOT,
    )?;
    let cfg = state
        .config
        .lock()
        .map(|c| c.clone())
        .unwrap_or_else(|_| Config::safe_default());
    // Jumlah widget aktif = jendela widget yang benar-benar hidup (host),
    // bukan sekadar slot enabled — lebih jujur saat ada widget gagal.
    let active_widgets = app
        .try_state::<widget_host::WidgetHost>()
        .and_then(|h| h.active_widget_count())
        .unwrap_or_else(|| cfg.widgets.iter().filter(|w| w.enabled).count());
    let log_lines = state
        .log_file
        .as_deref()
        .map(|p| tail_log_lines(p, 40))
        .unwrap_or_default();
    let snap = build_snapshot(
        raa_core::APP_VERSION,
        cfg.config_version,
        &state.config_outcome,
        &state.environment_snapshot(),
        active_widgets,
        state.log_file.as_deref().and_then(|p| p.to_str()),
        log_lines,
    );
    Ok(serde_json::to_value(&snap).unwrap_or_default())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        // Protokol konten Fase 2′ (D-04): widget:// hanya melayani berkas di
        // dalam folder widget yang bersangkutan; theme:// hanya .css tema.
        .register_uri_scheme_protocol("widget", |ctx, request| {
            match ctx.app_handle().try_state::<widget_host::WidgetHost>() {
                Some(host) => widget_host::serve_widget(&host, &request),
                None => widget_host::not_found_response(),
            }
        })
        .register_uri_scheme_protocol("theme", |ctx, request| {
            match ctx.app_handle().try_state::<widget_host::WidgetHost>() {
                Some(host) => widget_host::serve_theme(&host, &request),
                None => widget_host::not_found_response(),
            }
        })
        .invoke_handler(tauri::generate_handler![
            config_get,
            config_save,
            diagnostics_snapshot,
            widget_host::widget_system_stats,
            widget_host::widget_mpris_state
        ])
        .setup(|app| {
            // ---- paths --------------------------------------------------
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("."));
            std::fs::create_dir_all(&data_dir).ok();
            let log_dir = data_dir.join("logs");
            std::fs::create_dir_all(&log_dir).ok();
            let config_path = data_dir.join("config.json");

            // ---- config: read → validate → migrate → backup → fallback ---
            let (cfg, outcome) = config::load_or_default(&config_path);
            // logging AFTER paths exist; outcome lines go in via spans below.
            // Guard DIPINDAHKAN ke state aplikasi: bila hanya di-binding lokal
            // di scope setup, guard drop saat setup selesai dan SEMUA log
            // setelahnya hilang (bug laten Fase 1 — diperbaiki Fase 2′).
            if let Some(guard) = raa_core::diagnostics::log::init(&log_dir, cfg_debug()) {
                app.manage(guard);
            }
            let today_log = log_dir.join("raa-pockyisland.log");

            // ---- X11 provider (read-only) --------------------------------
            let provider = X11WindowProvider::connect().ok();
            let snapshot_env = match &provider {
                Some(p) => p.snapshot(),
                None => raa_core::system::EnvironmentSnapshot {
                    session_type: std::env::var("XDG_SESSION_TYPE")
                        .unwrap_or_else(|_| "unset".into()),
                    display: std::env::var("DISPLAY").unwrap_or_else(|_| "unset".into()),
                    compositor: CompositorState::Unknown,
                    primary_monitor: None,
                },
            };
            // D-08: compositor mati ⇒ mode solid. Phase 1 records it; the
            // visual switch arrives with the first themed windows (Phase 3+).
            match &snapshot_env.compositor {
                CompositorState::Absent => {
                    tracing::warn!(
                        "compositor tidak terdeteksi — mode solid fallback WAJIB (D-08)"
                    );
                }
                CompositorState::Active { .. } => {
                    tracing::info!("compositor aktif — transparansi tersedia");
                }
                CompositorState::Unknown => {
                    tracing::warn!("status compositor tidak diketahui (tanpa X11?)");
                }
            }
            if let Some(m) = &snapshot_env.primary_monitor {
                tracing::info!(
                    "monitor primer: {}x{} @ ({},{}) scale {}",
                    m.width,
                    m.height,
                    m.x,
                    m.y,
                    m.scale
                );
            }

            // ---- state ----------------------------------------------------
            app.manage(ShellState {
                config: Mutex::new(cfg.clone()),
                config_outcome: outcome.clone(),
                config_path: config_path.clone(),
                provider,
                log_file: Some(today_log),
            });

            // ---- widget engine (Fase 2′, §9.5) -----------------------------
            // Akar konten: mode dev (repo live) atau data aplikasi (seed).
            let (widgets_root, themes_root) = widget_host::resolve_content_roots(&data_dir);
            app.manage(widget_host::WidgetHost::new(
                widgets_root.clone(),
                themes_root.clone(),
            ));
            let active_widgets = widget_host::refresh_all_widgets(app.handle());
            widget_host::start_watcher(app.handle().clone(), widgets_root, themes_root);

            // ---- windows (charter §10.4, D-07 primary monitor) ------------
            let monitor =
                snapshot_env
                    .primary_monitor
                    .unwrap_or(raa_core::system::MonitorGeometry {
                        width: 1366,
                        height: 768,
                        x: 0,
                        y: 0,
                        scale: 1.0,
                    });

            // Island: top-center, transparent, always-on-top, no decorations.
            if cfg.island.enabled {
                spawn_role_window(app, WindowRole::Island, &monitor)?;
            }
            // Dock: bottom-center (contents arrive in Phase 4+).
            if cfg.dock.enabled {
                spawn_role_window(app, WindowRole::Dock, &monitor)?;
            }
            // Panel stays hidden until summoned (Phase 7 wires the shortcut
            // toggle; the window exists so the shortcut has something to show).
            if cfg.panel.enabled {
                spawn_role_window(app, WindowRole::Panel, &monitor)?;
            }
            // Settings + Diagnostics start hidden; opened from the tray.
            spawn_role_window(app, WindowRole::Settings, &monitor)?;
            spawn_role_window(app, WindowRole::Diagnostics, &monitor)?;

            // ---- tray PoKo (D-11 / §9.8) -----------------------------------
            let diagnostics_item =
                MenuItemBuilder::with_id("diagnostics", "Diagnostics").build(app)?;
            let settings_item = MenuItemBuilder::with_id("settings", "Settings").build(app)?;
            let island_toggle =
                MenuItemBuilder::with_id("toggle_island", "Tampil/sembunyikan Island")
                    .build(app)?;
            let dock_toggle =
                MenuItemBuilder::with_id("toggle_dock", "Tampil/sembunyikan Dock").build(app)?;
            let widgets_reload =
                MenuItemBuilder::with_id("reload_widgets", "Muat ulang widget").build(app)?;
            let quit_item = MenuItemBuilder::with_id("quit", "Keluar").build(app)?;
            let menu = MenuBuilder::new(app)
                .item(&settings_item)
                .item(&diagnostics_item)
                .separator()
                .item(&island_toggle)
                .item(&dock_toggle)
                .item(&widgets_reload)
                .separator()
                .item(&quit_item)
                .build()?;

            TrayIconBuilder::with_id("poko")
                .icon(app.default_window_icon().cloned().unwrap())
                .tooltip("Raa-PockyIsland — PoKo")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "diagnostics" => show_window(app, "diagnostics"),
                    "settings" => show_window(app, "settings"),
                    "toggle_island" => toggle_window(app, "island"),
                    "toggle_dock" => toggle_window(app, "dock"),
                    "reload_widgets" => {
                        tracing::info!("muat ulang widget dari tray");
                        widget_host::close_all_widget_windows(app);
                        widget_host::refresh_all_widgets(app);
                    }
                    "quit" => {
                        tracing::info!("keluar dari tray");
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // ---- global shortcut: panel (charter §9.4 Super+Space) --------
            if let Some(shortcut_plugin) =
                app.try_state::<tauri_plugin_global_shortcut::GlobalShortcut<tauri::Wry>>()
            {
                let key = cfg.panel.shortcut.clone();
                if let Err(e) = shortcut_plugin.on_shortcut(key.as_str(), move |app, _sc, _ev| {
                    show_window(app, "panel");
                }) {
                    tracing::warn!("shortcut panel '{}' gagal terpasang: {e}", key);
                }
            }

            // ---- autostart availability (Settings toggles it later) --------
            let _manager = app.state::<AutoLaunchManager>();
            tracing::info!(
                "autostart tersedia (enabled: {})",
                app.state::<AutoLaunchManager>()
                    .is_enabled()
                    .unwrap_or(false)
            );

            tracing::info!(
                "Raa-PockyIsland v{} siap — outcome config: {:?}, widget aktif: {active_widgets}",
                raa_core::APP_VERSION,
                outcome
            );
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("gagal menjalankan Raa-PockyIsland");
}

fn cfg_debug() -> bool {
    cfg!(debug_assertions)
}

/// Creates one role window at its computed primary-monitor position.
/// All shell chrome windows share: transparent, no decorations, skip taskbar,
/// not resizable (Phase 1 static layout; interactivity arrives with phases).
fn spawn_role_window(
    app: &tauri::App,
    role: WindowRole,
    monitor: &raa_core::system::MonitorGeometry,
) -> tauri::Result<()> {
    let (x, y, w, h) = place_role(role, monitor);
    let visible = !matches!(
        role,
        WindowRole::Settings | WindowRole::Diagnostics | WindowRole::Panel
    );
    let always_on_top = matches!(role, WindowRole::Island | WindowRole::Dock);
    // Vite multi-page menaruh keluaran di dist/src/<peran>/index.html (bukan <peran>.html).
    let html = format!("src/{}/index.html", role.label());
    let url = WebviewUrl::App(html.into());

    let builder = WebviewWindowBuilder::new(app, role.label(), url)
        .inner_size(f64::from(w), f64::from(h))
        .position(f64::from(x), f64::from(y))
        .decorations(false)
        .transparent(true)
        .resizable(false)
        .skip_taskbar(true)
        .visible(visible)
        .always_on_top(always_on_top);

    let window = builder.build()?;
    // Positioner re-check for the role's anchor (keeps us consistent with the
    // tauri-plugin-positioner semantics used in later phases for runtime moves).
    if role == WindowRole::Island {
        let _ = window.move_window(tauri_plugin_positioner::Position::TopCenter);
    } else if role == WindowRole::Dock {
        let _ = window.move_window(tauri_plugin_positioner::Position::BottomCenter);
    }
    tracing::info!("jendela '{}' dibuat ({w}x{h} @ ({x},{y}))", role.label());
    Ok(())
}

fn show_window(app: &AppHandle, label: &str) {
    if let Some(win) = app.get_webview_window(label) {
        if win.is_visible().unwrap_or(false) && label != "panel" {
            let _ = win.hide();
        } else {
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

fn toggle_window(app: &AppHandle, label: &str) {
    if let Some(win) = app.get_webview_window(label) {
        let visible = win.is_visible().unwrap_or(false);
        if visible {
            let _ = win.hide();
        } else {
            let _ = win.show();
        }
    }
}
