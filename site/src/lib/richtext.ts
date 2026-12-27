// Tiny inline formatter for the FAQ and wiki copy: `code`, **bold** and [text](url).
// The input is our own text from faq.ts / wiki.ts; it is escaped first, so nothing is trusted as HTML.
import { isGitHubNavigation } from "./github-links.mjs";

const escapeHtml = (s: string) =>
  s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

export function inline(text: string, base = ""): string {
  return escapeHtml(text)
    .replace(/`([^`]+)`/g, "<code>$1</code>")
    .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
    .replace(/\[([^\]]+)\]\((https?:\/\/[^)\s]+|\/[^)\s]*)\)/g, (_m, label: string, href: string) => {
      if (isGitHubNavigation(href)) return `<span class="link-label">${label}</span>`;
      const external = href.startsWith("http");
      const target = external ? href : `${base}${href}`;
      return `<a href="${target}"${external ? ' rel="noopener"' : ""}>${label}</a>`;
    });
}

export type Block =
  | { p: string }
  | { ul: string[] }
  | { ol: string[] }
  | { code: string }
  | { note: string }
  | { table: { head: string[]; rows: string[][] } };

export function slug(s: string): string {
  return s
    .toLowerCase()
    .replace(/[^a-z0-9Ѐ-ӿ]+/g, "-")
    .replace(/^-|-$/g, "");
}
