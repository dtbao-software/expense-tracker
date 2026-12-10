/** How Claude reaches this server's MCP endpoint (`crates/expense-server/src/mcp.rs`). */

/** Name the Claude Code command registers the server under. */
export const MCP_SERVER_NAME = "chitieu";

/** `<origin>/mcp`, whatever trailing slashes the origin came with. */
export function mcpUrl(origin: string): string {
  return `${origin.replace(/\/+$/, "")}/mcp`;
}

/** The one-line `claude mcp add` that connects Claude Code with `token`. */
export function mcpAddCommand(origin: string, token: string): string {
  return `claude mcp add --transport http ${MCP_SERVER_NAME} ${mcpUrl(origin)} --header "Authorization: Bearer ${token}"`;
}
