import { test } from "node:test";
import assert from "node:assert/strict";
import { downloadCount } from "./downloads.ts";
import { inline } from "./richtext.ts";

test("download counts accept the installer metric and reject invalid snapshots", () => {
  const snapshot = (downloads: unknown) => ({ metric: "github_windows_installer_downloads", downloads });
  assert.equal(downloadCount(snapshot(12)), 12);
  assert.equal(downloadCount(snapshot(0)), 0);
  for (const invalid of [-1, 1.5, Infinity, NaN, Number.MAX_SAFE_INTEGER + 1, "12", null]) {
    assert.equal(downloadCount(snapshot(invalid)), null);
  }
  assert.equal(downloadCount({ metric: "clicks", downloads: 50 }), null);
  assert.equal(downloadCount(null), null);
  assert.equal(downloadCount({}), null);
});

test("GitHub markdown links render as colored plain text", () => {
  assert.equal(inline("[v1.0.6](https://github.com/LunaFromTsb/Lunacord-Phoenix/releases/tag/v1.0.6)"), '<span class="link-label">v1.0.6</span>');
  assert.equal(inline("[Wiki](/wiki)", "/Lunacord-Phoenix"), '<a href="/Lunacord-Phoenix/wiki">Wiki</a>');
});
