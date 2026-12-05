module.exports = async () => {
  const { startApp, startBrowser } = await import("./servers.mjs");
  const app = await startApp();
  const browser = await startBrowser();
  return async () => {
    await browser.close();
    await app.close();
  };
};
