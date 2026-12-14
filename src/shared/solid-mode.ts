/**
 * Solid-mode fallback (D-08): if diagnostics report no compositor, windows
 * switch to opaque surfaces instead of failing as black boxes.
 */
import { diagnosticsSnapshot } from "./ipc";

export async function applySolidModeIfNeeded(): Promise<void> {
  try {
    const snap = await diagnosticsSnapshot();
    const compositor = snap.environment.compositor;
    const absent = compositor !== null && "absent" in compositor;
    if (absent) {
      document.documentElement.dataset.solidMode = "true";
    }
  } catch {
    // Diagnostics unavailable (e.g. capability not granted): leave the
    // transparent default. Never crash chrome over it (§10.9).
  }
}
