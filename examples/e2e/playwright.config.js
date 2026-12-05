const { defineConfig } = require("@playwright/test");

module.exports = defineConfig({
  testDir: "tests",
  workers: 1,
  reporter: "list",
  globalSetup: "./global-setup.js",
  use: {
    baseURL: "http://localhost:5173",
  },
});
