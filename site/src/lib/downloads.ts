// Public read-only snapshot maintained in the separate Downloads repository.
export const DOWNLOADS_URL = "https://raw.githubusercontent.com/LunaFromTsb/Lunacord-Phoenix-Downloads/main/data.json";

export function downloadCount(data: unknown): number | null {
  if (!data || typeof data !== "object") return null;
  const value = data as Record<string, unknown>;
  return value.metric === "github_windows_installer_downloads"
    && typeof value.downloads === "number"
    && Number.isSafeInteger(value.downloads) && value.downloads >= 0
    ? value.downloads : null;
}

export async function getDownloads(): Promise<number | null> {
  try {
    // raw.githubusercontent.com may serve a cached snapshot briefly; unique query avoids that
    // edge so the visible number follows the latest counter sync instead of an old CDN copy.
    const url = `${DOWNLOADS_URL}?_=${Date.now()}`;
    const response = await fetch(url, { cache: "no-store", signal: AbortSignal.timeout(5000) });
    return response.ok ? downloadCount(await response.json()) : null;
  } catch {
    return null;
  }
}
