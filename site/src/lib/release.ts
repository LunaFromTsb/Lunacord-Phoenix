// The latest GitHub release, read once at build time. The site rebuilds on every published
// release (.github/workflows/pages.yml), so the buttons always point at current files.
// If GitHub cannot be reached, keep the download linked to the last known Windows EXE.

export const REPO = "https://github.com/LunaFromTsb/Lunacord-Phoenix";
export const LATEST = `${REPO}/releases/latest`;
const WINDOWS_INSTALLER = `${REPO}/releases/download/v1.0.6/lunacord-phoenix-installer_1.0.6_x64-setup.exe`;

export type Target = "windows";

export interface Release {
  tag: string | null;
  url: string;
  assets: Record<Target, string>;
}

const PATTERNS: Record<Target, RegExp> = {
  windows: /_x64-setup\.exe$/,
};

function fallback(): Release {
  const assets: Record<Target, string> = { windows: WINDOWS_INSTALLER };
  return { tag: null, url: LATEST, assets };
}

let cached: Promise<Release> | null = null;

export function getRelease(): Promise<Release> {
  cached ??= load();
  return cached;
}

async function load(): Promise<Release> {
  try {
    const headers: Record<string, string> = { Accept: "application/vnd.github+json" };
    if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
    const res = await fetch("https://api.github.com/repos/LunaFromTsb/Lunacord-Phoenix/releases/latest", {
      headers,
      signal: AbortSignal.timeout(10_000),
    });
    if (!res.ok) return fallback();
    const data = (await res.json()) as { tag_name: string; html_url: string; assets: { name: string; browser_download_url: string }[] };
    const out = fallback();
    out.tag = data.tag_name;
    out.url = data.html_url;
    for (const [target, re] of Object.entries(PATTERNS) as [Target, RegExp][]) {
      const hit = data.assets.find((a) => re.test(a.name));
      if (hit) out.assets[target] = hit.browser_download_url;
    }
    return out;
  } catch {
    return fallback();
  }
}

// Lunacord Phoenix Portable (github.com/LunaFromTsb/Lunacord-Phoenix-portable): its latest release, if it has one.
// Before the first release `zip` is null and the download page shows "coming soon" with a link
// to the repository; the daily rebuild turns the button on once a release is out.
export const PORTABLE_REPO = "https://github.com/LunaFromTsb/Lunacord-Phoenix-portable";

export interface PortableRelease {
  tag: string | null;
  zip: string | null;
}

let portableCached: Promise<PortableRelease> | null = null;

export function getPortableRelease(): Promise<PortableRelease> {
  portableCached ??= loadPortable();
  return portableCached;
}

async function loadPortable(): Promise<PortableRelease> {
  try {
    const headers: Record<string, string> = { Accept: "application/vnd.github+json" };
    if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
    const res = await fetch("https://api.github.com/repos/LunaFromTsb/Lunacord-Phoenix-portable/releases/latest", {
      headers,
      signal: AbortSignal.timeout(10_000),
    });
    if (!res.ok) return { tag: null, zip: null };
    const data = (await res.json()) as { tag_name: string; assets: { name: string; browser_download_url: string }[] };
    const hit = data.assets.find((a) => /^Lunacord Phoenix-Portable-.*-win-x64\.zip$/.test(a.name));
    return { tag: data.tag_name, zip: hit ? hit.browser_download_url : null };
  } catch {
    return { tag: null, zip: null };
  }
}
