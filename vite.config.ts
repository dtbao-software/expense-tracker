import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST;

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [react(), tailwindcss()],

  // `@/` is the shadcn/ui import alias (mirrored in tsconfig.json `paths`). A
  // root-relative replacement keeps this file free of Node imports.
  resolve: {
    alias: [{ find: /^@\//, replacement: "/src/" }],
  },

  // Vite options tailored for Tauri development and only applied in `tauri dev` or `tauri build`
  //
  // 1. prevent Vite from obscuring rust errors
  clearScreen: false,
  // 2. tauri expects a fixed port, fail if that port is not available
  server: {
    // 1420 is Tauri's default but is taken on this machine by another app.
    port: 1430,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1431,
        }
      : undefined,
    watch: {
      // 3. tell Vite to ignore watching `src-tauri`
      ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**"],
    },
    // The web app in a browser (`pnpm dev`) talks to a local `expense-server serve`
    // on its default port, same-origin as in production, so the session cookie works.
    proxy: {
      "/api": "http://127.0.0.1:8787",
      "/downloads": "http://127.0.0.1:8787",
    },
  },
}));
