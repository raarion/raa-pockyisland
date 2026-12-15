/**
 * PoKo Island — Phase 1 renders the Idle pill only (a clock).
 * The state machine (Notification > Music > System > Idle, D-10) arrives in
 * Fase 3′; this keeps the window real and testable from day one.
 */
import { applySolidModeIfNeeded } from "../shared/solid-mode";
import { watchTheme } from "../shared/theme";

const clock = document.getElementById("clock");

function tick(): void {
  if (clock === null) return;
  const now = new Date();
  const hh = String(now.getHours()).padStart(2, "0");
  const mm = String(now.getMinutes()).padStart(2, "0");
  clock.textContent = `${hh}:${mm}`;
}

tick();
window.setInterval(tick, 1_000);
void applySolidModeIfNeeded();
void watchTheme();
