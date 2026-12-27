import { defineConfig } from "astro/config";
import { readdir, readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { disableGitHubNavigation } from "./src/lib/github-links.mjs";

// Project site at https://lunafromtsb.github.io/Lunacord-Phoenix/.
export default defineConfig({
  site: "https://lunafromtsb.github.io",
  base: "/Lunacord-Phoenix",
  trailingSlash: "ignore",
  build: { format: "directory" },
  integrations: [{
    name: "inert-github-navigation",
    hooks: {
      "astro:build:done": async ({ dir }) => {
        const visit = async (folder) => {
          for (const entry of await readdir(folder, { withFileTypes: true })) {
            const path = join(folder, entry.name);
            if (entry.isDirectory()) await visit(path);
            else if (entry.name.endsWith(".html")) {
              const html = await readFile(path, "utf8");
              const output = disableGitHubNavigation(html);
              if (output !== html) await writeFile(path, output);
            }
          }
        };
        await visit(fileURLToPath(dir));
      },
    },
  }],
});
