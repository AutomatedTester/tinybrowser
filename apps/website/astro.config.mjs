import { defineConfig } from "astro/config"
import solid from "@astrojs/solid-js"

export default defineConfig({
  site: "https://tinybrowser.ericc.ch/",
  compressHTML: true,
  integrations: [solid()],
  redirects: {
    "/demo": "/",
  },
  vite: {
    worker: {
      format: "es",
    },
  },
  server: {
    allowedHosts: [".barbel-fish.ts.net"],
  },
})
