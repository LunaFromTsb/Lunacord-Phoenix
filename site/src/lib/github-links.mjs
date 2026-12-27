/** GitHub navigation is displayed as text; release files can still download directly. */
export function isGitHubNavigation(href, { keepDirectDownloads = true } = {}) {
  let url;
  try { url = new URL(href.replace(/&amp;/g, "&"), "https://lunafromtsb.github.io"); } catch { return false; }
  const host = url.hostname.toLowerCase();
  if (host !== "github.com" && !host.endsWith(".github.com")) return false;
  const direct = host === "github.com"
    && /^\/[^/]+\/[^/]+\/releases\/(?:download\/[^/]+|latest\/download)\/[^/]+\.(?:exe|msi|zip)$/i.test(url.pathname);
  return !(keepDirectDownloads && direct);
}

/** Applied to every generated HTML page, including links supplied by catalog data. */
export function disableGitHubNavigation(html, options) {
  return html.replace(/<a\b([^>]*)>([\s\S]*?)<\/a\s*>/gi, (anchor, attributes, content) => {
    const match = /(?:^|\s)href\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'=<>`]+))/i.exec(attributes);
    const href = match && (match[1] ?? match[2] ?? match[3]);
    return href && isGitHubNavigation(href, options)
      ? `<span class="link-label">${content}</span>`
      : anchor;
  });
}
