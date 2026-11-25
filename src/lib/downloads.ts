/** Labelling and ordering of the installers the server offers at /downloads. */

export type DownloadFile = { name: string; size: number };
export type Platform = "windows" | "linux" | "other";

export function platformOf(name: string): Platform {
  const lower = name.toLowerCase();
  if (lower.endsWith(".exe") || lower.endsWith(".msi")) return "windows";
  if (lower.endsWith(".deb") || lower.endsWith(".appimage") || lower.endsWith(".rpm")) return "linux";
  return "other";
}

export const PLATFORM_LABEL: Record<Platform, string> = {
  windows: "Windows",
  linux: "Linux",
  other: "Tệp khác",
};

const SIZE_FORMAT = new Intl.NumberFormat("vi-VN", { maximumFractionDigits: 1 });

/** `2,8 MB`: one decimal at most, Vietnamese decimal comma. */
export function fileSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const kb = bytes / 1024;
  if (kb < 1024) return `${SIZE_FORMAT.format(kb)} KB`;
  return `${SIZE_FORMAT.format(kb / 1024)} MB`;
}

function visitorPlatform(userAgent: string): Platform {
  if (/Windows/i.test(userAgent)) return "windows";
  // Android also says "Linux"; there is no Android build, so it gets the plain order.
  if (/Linux/i.test(userAgent) && !/Android/i.test(userAgent)) return "linux";
  return "other";
}

/** The visitor's own platform first, then the rest; stable within a group. */
export function sortForPlatform<T extends DownloadFile>(files: T[], userAgent: string): T[] {
  const mine = visitorPlatform(userAgent);
  const rank = (f: T) => (platformOf(f.name) === mine ? 0 : 1);
  return [...files].sort((a, b) => rank(a) - rank(b));
}

/** `0.10.0` from "…_0.10.0_x64-setup.exe" as numbers; none sorts below any version. */
function versionOf(name: string): number[] {
  const m = /(\d+)\.(\d+)\.(\d+)/.exec(name);
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : [-1];
}

function newer(a: number[], b: number[]): number {
  for (let i = 0; i < Math.max(a.length, b.length); i++) {
    const d = (a[i] ?? 0) - (b[i] ?? 0);
    if (d !== 0) return d;
  }
  return 0;
}

/** The file one platform's row links to: Windows the installer, Linux the AppImage. */
function isOffered(name: string): boolean {
  const lower = name.toLowerCase();
  return platformOf(name) === "windows" || lower.endsWith(".appimage");
}

/**
 * The download list: one installer per platform (Windows `.exe`/`.msi`, Linux
 * `.AppImage`), the highest version in the name, ties to the first name; the
 * visitor's own platform first. Everything else in the folder, the `.deb` and
 * older versions included, stays downloadable by its URL but is not listed.
 */
export function pickInstallers<T extends DownloadFile>(files: T[], userAgent: string): T[] {
  const best = new Map<Platform, T>();
  const byName = [...files].sort((a, b) => a.name.localeCompare(b.name));
  for (const f of byName) {
    if (!isOffered(f.name)) continue;
    const platform = platformOf(f.name);
    const current = best.get(platform);
    if (!current || newer(versionOf(f.name), versionOf(current.name)) > 0) best.set(platform, f);
  }
  const picked = (["windows", "linux"] as const).flatMap((p) => (best.has(p) ? [best.get(p)!] : []));
  return sortForPlatform(picked, userAgent);
}
