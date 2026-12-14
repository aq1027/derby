// A fresh browser for every test.
//
// Playwright normally shares one browser between the tests of a project. With the WSL2 GPU
// (gpu.js), a game page in a browser that has already run another game page stalled more often,
// so each test gets its own browser, built from the project's options. Launching one costs about
// half a second.

const base = require("@playwright/test");

const test = base.test.extend({
  page: async ({ playwright, browserName }, use, testInfo) => {
    const options = testInfo.project.use;
    const browser = await playwright[browserName].launch(options.launchOptions ?? {});
    try {
      const context = await browser.newContext({
        baseURL: options.baseURL,
        viewport: options.viewport,
        deviceScaleFactor: options.deviceScaleFactor,
        isMobile: options.isMobile,
        hasTouch: options.hasTouch,
        userAgent: options.userAgent,
        serviceWorkers: options.serviceWorkers,
      });
      await use(await context.newPage());
    } finally {
      await browser.close();
    }
  },
});

module.exports = { test, expect: base.expect };
