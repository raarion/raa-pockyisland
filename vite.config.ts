import { defineConfig } from "vite";

// Multi-page shell: one entry per window role (charter §10.3).
export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
  },
  envPrefix: ["VITE_", "TAURI_ENV_"],
  build: {
    target: "es2022",
    rollupOptions: {
      input: {
        island: "src/island/index.html",
        dock: "src/dock/index.html",
        panel: "src/panel/index.html",
        settings: "src/settings/index.html",
        diagnostics: "src/diagnostics/index.html",
      },
    },
  },
});
