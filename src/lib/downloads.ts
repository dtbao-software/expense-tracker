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
