/**
 * Diagnostics page (D-11, §10.10): version, environment, compositor,
 * monitor, config outcome, widget count, log tail — one snapshot command.
 */
import { diagnosticsSnapshot, type DiagnosticsSnapshot } from "../shared/ipc";
import { watchTheme } from "../shared/theme";

function describeCompositor(c: DiagnosticsSnapshot["environment"]["compositor"]): string {
  if (c === null) return "tidak tersedia";
  if ("active" in c) return `aktif (owner 0x${c.active.owner_window.toString(16)}) — transparansi tersedia`;
  if ("absent" in c) return "mati — mode solid fallback aktif (D-08)";
  return "tidak diketahui";
}

function render(snap: DiagnosticsSnapshot): void {
  const facts = document.getElementById("facts");
  const log = document.getElementById("log");
  if (facts === null || log === null) return;

  const m = snap.environment.primary_monitor;
  const rows: Array<[string, string, string?]> = [
    ["Versi aplikasi", snap.app_version],
    ["Versi config", String(snap.config_version)],
    ["Hasil config", snap.config_outcome],
    ["Sesi", snap.environment.session_type],
    ["Display", snap.environment.display],
    ["Compositor", describeCompositor(snap.environment.compositor)],
    [
      "Monitor primer",
      m === null ? "tidak terbaca" : `${m.width}×${m.height} @ (${m.x},${m.y}) · scale ${m.scale}`,
    ],
    ["Widget aktif", String(snap.active_widgets)],
    ["Berkas log", snap.log_file ?? "—"],
  ];

  facts.replaceChildren();
  for (const [k, v] of rows) {
    const dt = document.createElement("dt");
    dt.textContent = k;
    const dd = document.createElement("dd");
    dd.textContent = v;
    facts.append(dt, dd);
  }
  log.textContent =
    snap.recent_log_lines.length > 0 ? snap.recent_log_lines.join("\n") : "(belum ada log)";
}

async function main(): Promise<void> {
  try {
    const snap = await diagnosticsSnapshot();
    render(snap);
  } catch (e) {
    const facts = document.getElementById("facts");
    if (facts !== null) facts.textContent = `gagal memuat diagnostik: ${String(e)}`;
  }
}

void watchTheme();
void main();
