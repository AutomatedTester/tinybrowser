import { defineConfig } from "astro/config"
import solid from "@astrojs/solid-js"

// The WPT dashboard is a route, not a base path: the home page is the same
// site, and the raw data lives under /wpt/data so a run can be fetched with
// curl. The home page hydrates the Solid 2.0 demo island, and the old `/demo`
// URL redirects there because launch links point at it.
export default defineConfig({
  site: "https://tinybrowser.ericc.ch/",
  compressHTML: true,
  integrations: [solid()],
  redirects: {
    "/demo": "/",
  },
  // Dev is reached from a phone through `tailscale serve`, which proxies to
  // this port and forwards the tailnet hostname as the Host header.
  server: {
    allowedHosts: [".barbel-fish.ts.net"],
  },
})
