import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// The Tauri window loads the dev server on a fixed port, see
// src-tauri/tauri.conf.json.
export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  // Data files stay one JSON text that is parsed when it is needed. As a module
  // with an export per key every catalog was larger and slower to load.
  json: { namedExports: false, stringify: true },
  server: { port: 5287, strictPort: true },
  build: {
    target: "es2022",
    chunkSizeWarningLimit: 4096,
  },
});
