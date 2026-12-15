/**
 * Settings — the ONLY window that may write config (charter B.3).
 * Phase 1 scope: component toggles (island/dock/panel) written to the same
 * config.json the CLI/hand-editing path uses — one source of truth (D-06).
 * Pinned-app list & theme picker arrive with Fase 4′.
 */
import { configGet, configSave, type AppConfig } from "../shared/ipc";
import { watchTheme } from "../shared/theme";

const status = document.getElementById("status") as HTMLParagraphElement | null;
const saveBtn = document.getElementById("save") as HTMLButtonElement | null;
function requireChecked(id: string): HTMLInputElement {
  const el = document.getElementById(id);
  if (!(el instanceof HTMLInputElement)) {
    throw new Error(`elemen #${id} tidak ditemukan`);
  }
  return el;
}

const checkboxes = {
  island: requireChecked("island-enabled"),
  dock: requireChecked("dock-enabled"),
  panel: requireChecked("panel-enabled"),
};

let baseline: AppConfig | null = null;

function setStatus(text: string): void {
  if (status !== null) status.textContent = text;
}

function dirty(): boolean {
  if (baseline === null) return false;
  return (
    checkboxes.island?.checked !== baseline.island.enabled ||
    checkboxes.dock?.checked !== baseline.dock.enabled ||
    checkboxes.panel?.checked !== baseline.panel.enabled
  );
}

function refreshSave(): void {
  if (saveBtn === null) return;
  saveBtn.disabled = !dirty();
  saveBtn.textContent = dirty() ? "Simpan" : "Tersimpan";
}

async function load(): Promise<void> {
  try {
    const cfg = await configGet();
    baseline = cfg;
    checkboxes.island.checked = cfg.island.enabled;
    checkboxes.dock.checked = cfg.dock.enabled;
    checkboxes.panel.checked = cfg.panel.enabled;
    setStatus(
      `config v${cfg.config_version} dimuat — ${cfg.widgets.length} widget terdaftar`,
    );
    refreshSave();
  } catch (e) {
    setStatus(`gagal memuat config: ${String(e)}`);
  }
}

async function save(): Promise<void> {
  if (baseline === null || saveBtn === null) return;
  const next: AppConfig = structuredClone(baseline);
  next.island.enabled = checkboxes.island.checked;
  next.dock.enabled = checkboxes.dock.checked;
  next.panel.enabled = checkboxes.panel.checked;
  saveBtn.disabled = true;
  try {
    await configSave(next);
    baseline = next;
    setStatus("tersimpan ke config.json");
  } catch (e) {
    setStatus(`gagal menyimpan: ${String(e)}`);
    saveBtn.disabled = false;
  }
  refreshSave();
}

for (const cb of Object.values(checkboxes)) {
  cb.addEventListener("change", refreshSave);
}
saveBtn?.addEventListener("click", () => void save());

void watchTheme();
void load();
