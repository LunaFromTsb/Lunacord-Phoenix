// Public read-only snapshot maintained in the separate Downloads repository.
export const DOWNLOADS_URL = "https://raw.githubusercontent.com/LunaFromTsb/Lunacord-Phoenix-Downloads/main/data.json";
const LATEST_RELEASE_URL = "https://api.github.com/repos/LunaFromTsb/Lunacord-Phoenix/releases/latest";

export function downloadCount(data: unknown): number | null {
  if (!data || typeof data !== "object") return null;
  const value = data as Record<string, unknown>;
  return value.metric === "github_windows_installer_downloads"
    && typeof value.downloads === "number"
    && Number.isSafeInteger(value.downloads) && value.downloads >= 0
    ? value.downloads : null;
}

export function latestInstallerDownloadCount(data: unknown): number | null {
  if (!data || typeof data !== "object") return null;
  const assets = (data as Record<string, unknown>).assets;
  if (!Array.isArray(assets)) return null;
  const installer = assets.find((asset) => asset && typeof asset === "object"
    && typeof (asset as Record<string, unknown>).name === "string"
    && /^lunacord-phoenix-installer_\d+\.\d+\.\d+_x64-setup\.exe$/.test((asset as Record<string, string>).name));
  if (!installer || typeof (installer as Record<string, unknown>).download_count !== "number") return null;
  const count = (installer as Record<string, number>).download_count;
  return Number.isSafeInteger(count) && count >= 0 ? count : null;
}

export async function getDownloads(): Promise<number | null> {
  // Ask GitHub for the latest release asset count on page load. The separate JSON snapshot
  // remains a fallback for API outages or rate limits.
  try {
    const response = await fetch(`${LATEST_RELEASE_URL}?_=${Date.now()}`, {
      headers: { Accept: "application/vnd.github+json" },
      cache: "no-store",
      signal: AbortSignal.timeout(5000),
    });
    if (response.ok) {
      const count = latestInstallerDownloadCount(await response.json());
      if (count !== null) return count;
    }
  } catch { /* use the snapshot below */ }

  try {
    const response = await fetch(`${DOWNLOADS_URL}?_=${Date.now()}`, { cache: "no-store", signal: AbortSignal.timeout(5000) });
    return response.ok ? downloadCount(await response.json()) : null;
  } catch { return null; }
}
