/// <reference types="vite/client" />

import type { ExpenseApi } from "./lib/api";

declare global {
  interface Window {
    /** Injected by `electron/preload.cjs`; the only channel to the main process. */
    api: ExpenseApi;
  }
}
