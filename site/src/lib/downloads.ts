// Public read-only snapshot maintained in the separate Downloads repository.
export const DOWNLOADS_URL = "https://raw.githubusercontent.com/LunaFromTsb/Lunacord-Phoenix-Downloads/main/data.json";
const RELEASES_URL = "https://api.github.com/repos/LunaFromTsb/Lunacord-Phoenix/releases?per_page=100";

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

export function installerDownloadsTotal(data: unknown): number | null {
  if (!Array.isArray(data)) return null;
  let total = 0;
  let foundInstaller = false;
  for (const release of data) {
    if (!release || typeof release !== "object") continue;
    const value = release as Record<string, unknown>;
    if (value.draft === true || value.prerelease === true || !Array.isArray(value.assets)) continue;
    for (const asset of value.assets) {
      if (!asset || typeof asset !== "object") continue;
      const item = asset as Record<string, unknown>;
      if (typeof item.name !== "string"
        || !/^lunacord-phoenix-installer_\d+\.\d+\.\d+_x64-setup\.exe$/.test(item.name)) continue;
      if (typeof item.download_count !== "number" || !Number.isSafeInteger(item.download_count) || item.download_count < 0) return null;
      total += item.download_count;
      foundInstaller = true;
    }
  }
  return foundInstaller ? total : null;
}

export async function getDownloads(): Promise<number | null> {
  // Read all published Windows installer counts on page load so the site matches the
  // cumulative total in the Downloads repository snapshot.
  try {
    const response = await fetch(`${RELEASES_URL}&_=${Date.now()}`, {
      headers: { Accept: "application/vnd.github+json" },
      cache: "no-store",
      signal: AbortSignal.timeout(5000),
    });
    if (response.ok) {
      const count = installerDownloadsTotal(await response.json());
      if (count !== null) return count;
    }
  } catch { /* use the snapshot below */ }

  try {
    const response = await fetch(`${DOWNLOADS_URL}?_=${Date.now()}`, { cache: "no-store", signal: AbortSignal.timeout(5000) });
    return response.ok ? downloadCount(await response.json()) : null;
  } catch { return null; }
}
