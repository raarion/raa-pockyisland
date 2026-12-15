/**
 * Raa-Dock — Phase 1 renders an empty rail only (pinned apps arrive in
 * Fase 4′, running apps in Fase 5′, auto-hide in Fase 5′).
 * Fase 2′: tampilan rel dikendalikan theme://<dock_theme>/dock.css (§9.3).
 */
import { applySolidModeIfNeeded } from "../shared/solid-mode";
import { watchTheme } from "../shared/theme";

void applySolidModeIfNeeded();
void watchTheme(true);
