/**
 * IPC client — the ONLY sanctioned way windows talk to Rust (charter §10.5).
 * Commands are namespaced and mirrored in src-tauri/src/ipc/mod.rs.
 */
import { invoke } from "@tauri-apps/api/core";

export interface AppConfig {
  config_version: number;
  island: { enabled: boolean; position: string };
  dock: {
    enabled: boolean;
    position: string;
    dock_mode: string;
    dock_theme: string;
    hover_margin_px: number;
    hide_delay_ms: number;
    pinned_apps: string[];
  };
  panel: { enabled: boolean; shortcut: string };
  widgets: Array<{
    id: string;
    x: number;
    y: number;
    enabled: boolean;
    config: Record<string, unknown>;
  }>;
  theme: string;
}

/** Diagnostics snapshot (D-11): everything support needs, one command. */
export interface DiagnosticsSnapshot {
  app_version: string;
  config_version: number;
  config_outcome: string;
  environment: {
    session_type: string;
    display: string;
    compositor:
      | { active: { owner_window: number } }
      | { absent: [] }
      | { unknown: [] };
    primary_monitor: {
      width: number;
      height: number;
      x: number;
      y: number;
      scale: number;
    } | null;
  };
  active_widgets: number;
  log_file: string | null;
  recent_log_lines: string[];
}

export function configGet(): Promise<AppConfig> {
  return invoke<AppConfig>("config_get");
}

export function configSave(cfg: AppConfig): Promise<void> {
  return invoke<void>("config_save", { newConfig: cfg });
}

export function diagnosticsSnapshot(): Promise<DiagnosticsSnapshot> {
  return invoke<DiagnosticsSnapshot>("diagnostics_snapshot");
}
