/**
 * Theme loader — memasang `theme://<nama>/variables.css` di atas style dasar
 * (charter §9.7, Fase 2′) dan mengikuti event `theme:changed` (hot reload).
 * Dock juga memuat `theme://<dock_theme>/dock.css` (§9.3: tampilan Dock
 * dikendalikan dock.css di folder tema).
 */
import { listen } from "@tauri-apps/api/event";
import { configGet } from "./ipc";

const LINK_ID = "raa-theme-vars";
const DOCK_LINK_ID = "raa-theme-dock";

function applyLink(id: string, href: string): void {
  document.getElementById(id)?.remove();
  const link = document.createElement("link");
  link.id = id;
  link.rel = "stylesheet";
  // cache-buster: perubahan berkas tema harus terlihat tanpa restart (§9.5)
  link.href = `${href}?v=${Date.now()}`;
  document.head.appendChild(link);
}

/** Memasang variabel tema dasar + (opsional) dock.css tema Dock. */
export function applyTheme(theme: string, dockTheme?: string): void {
  applyLink(LINK_ID, `theme://${theme}/variables.css`);
  if (dockTheme !== undefined) {
    applyLink(DOCK_LINK_ID, `theme://${dockTheme}/dock.css`);
  }
}

/** Pasang tema dari config lalu berlangganan perubahan tema. */
export async function watchTheme(withDock = false): Promise<void> {
  try {
    const cfg = await configGet();
    applyTheme(cfg.theme, withDock ? cfg.dock.dock_theme : undefined);
  } catch (e) {
    // Tanpa host/config (mis. dev browser) — tetap pakai tema dasar bundle.
    console.info("tema dari config tidak tersedia:", String(e));
  }

  try {
    await listen<{ theme: string }>("theme:changed", (event) => {
      const theme = event.payload?.theme ?? "default";
      applyLink(LINK_ID, `theme://${theme}/variables.css`);
      if (withDock) {
        // dock_theme tidak berubah lewat event; muat ulang dengan nama sama.
        const dockLink = document.getElementById(DOCK_LINK_ID);
        const href = dockLink?.getAttribute("href") ?? "";
        const base = href.split("?")[0];
        if (base) applyLink(DOCK_LINK_ID, base);
      }
    });
  } catch {
    // Tanpa izin event — tema tetap terpasang, hanya tidak ikut berubah live.
  }
}
