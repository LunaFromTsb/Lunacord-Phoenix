import { test } from "node:test";
import assert from "node:assert/strict";
import { disableGitHubNavigation, isGitHubNavigation } from "./github-links.mjs";

test("GitHub pages become plain colored text without navigation or click handlers", () => {
  for (const href of ["https://github.com", "//github.com/LunaFromTsb/Lunacord-Phoenix", "https://www.github.com/LunaFromTsb/Lunacord-Phoenix", "https://github.com/LunaFromTsb/Lunacord-Phoenix/releases/tag/v1.6.2"]) {
    const html = `<a class="btn" href="${href}" data-burn onclick="navigate()"><b>Release</b></a>`;
    assert.equal(disableGitHubNavigation(html), '<span class="link-label"><b>Release</b></span>');
  }
});

test("direct release downloads remain usable while release pages do not", () => {
  const file = 'https://github.com/LunaFromTsb/Lunacord-Phoenix/releases/download/v1.6.2/setup.exe';
  const anchor = `<a href="${file}" download>Download</a>`;
  assert.equal(disableGitHubNavigation(anchor), anchor);
  assert.equal(isGitHubNavigation('https://github.com/LunaFromTsb/Lunacord-Phoenix/releases/latest'), true);
  assert.equal(isGitHubNavigation('https://github.com/LunaFromTsb/Lunacord-Phoenix/releases/latest/download/app.zip'), false);
});

test("site, Discord and other external links keep their behavior", () => {
  for (const href of ['/Lunacord-Phoenix/plugins/', 'https://discord.gg/shMmM2uS86', 'https://lunafromtsb.github.io/Lunacord-Phoenix/']) {
    const html = `<a href="${href}">Open</a>`;
    assert.equal(disableGitHubNavigation(html), html);
  }
  assert.equal(disableGitHubNavigation('<a data-href="https://github.com" href="/plugins">Plugins</a>'), '<a data-href="https://github.com" href="/plugins">Plugins</a>');
});
