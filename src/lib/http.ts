/**
 * Pure helpers of the HTTP transport to the server's REST API (`/api/...`).
 * No fetch and no DOM here, so `pnpm test` runs them on plain Node.
 */

/** Shown when the request never got an answer (offline, DNS, server stopped). */
export const NETWORK_ERROR = "Không kết nối được máy chủ. Kiểm tra mạng rồi thử lại.";

const UNREACHABLE = "Không kết nối được máy chủ. Máy chủ có thể đang tắt.";
const SESSION_EXPIRED = "Phiên đăng nhập đã hết hạn. Hãy đăng nhập lại.";

/** `/api/<segment>/<segment>...`, each segment URL-encoded. */
export function apiPath(...segments: (string | number)[]): string {
  return "/api/" + segments.map((s) => encodeURIComponent(String(s))).join("/");
}

/**
 * The message for a failed response. The server answers `{ "error": "..." }` in
 * Vietnamese; a proxy in front of it (Cloudflare when the origin is down) answers
 * with an HTML page, which must never reach the screen.
 */
export function errorFromResponse(status: number, bodyText: string): string {
  try {
    const parsed: unknown = JSON.parse(bodyText);
    if (
      parsed !== null &&
      typeof parsed === "object" &&
      "error" in parsed &&
      typeof parsed.error === "string" &&
      parsed.error
    ) {
      return parsed.error;
    }
  } catch {
    // Not JSON: fall through to the status.
  }
  if (status === 401) return SESSION_EXPIRED;
  // 530: Cloudflare's "origin unreachable" for a tunnel whose server is down.
  if (status === 502 || status === 503 || status === 504 || status === 530) return UNREACHABLE;
  return `Máy chủ trả về lỗi ${status}.`;
}
