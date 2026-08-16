import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// https://vite.dev/config/
export default defineConfig({
  plugins: [react(), tailwindcss()],

  // Electron loads the built bundle over file://, where an absolute /assets/ path
  // resolves to the drive root and every asset 404s.
  base: "./",

  // Don't obscure main-process errors printed into the same terminal.
  clearScreen: false,

  server: {
    // 1420 is Tauri's old default but is taken on this machine by another app;
    // electron/main.js falls back to this exact port in an unpackaged run.
    port: 1430,
    strictPort: true,
    watch: {
      // Reloading the renderer does nothing for a main-process edit.
      ignored: ["**/electron/**", "**/release/**"],
    },
  },
});
