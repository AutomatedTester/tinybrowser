const { test: base, chromium } = require("@playwright/test");

const test = base.extend({
  browser: [
    async ({}, use) => {
      const browser = await chromium.connectOverCDP("http://localhost:9222");
      await use(browser);
      await browser.close();
    },
    { scope: "worker" },
  ],
});

module.exports = { test, expect: base.expect };
