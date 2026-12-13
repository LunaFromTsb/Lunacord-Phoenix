import { defineConfig } from "astro/config";

// Project site at https://lunafromtsb.github.io/Lunacord-Phoenix/.
export default defineConfig({
  site: "https://lunafromtsb.github.io",
  base: "/Lunacord-Phoenix",
  trailingSlash: "ignore",
  build: { format: "directory" },
});
