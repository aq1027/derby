// Browser checks for the built game (spec 006 touch and mobile controls), run with Playwright.
//
// Build the game first (its own folder, so a running `trunk serve`, which writes to dist/, is
// left alone), then run the tests, both from tests/e2e:
//   npm run build
//   npm test                 (Android-style phone and tablet in Chromium, and desktop)
//   npm run test:webkit      (adds iPhone and iPad in WebKit; needs WebKit's system packages:
//                             sudo env "PATH=$PATH" npx playwright install-deps webkit)
//
// The game is served from ../../target/e2e-dist on 127.0.0.1:4173. Screenshots for a person (or
// Claude) to look at are written to tests/e2e/screenshots/<project>/.
//
// Emulation is not a real phone: no notch, no moving address bar, and a desktop graphics card
// (so frame rates say nothing about a phone). Real-device checks in tests/browser-smoke.md still
// decide a release.

const { defineConfig, devices } = require("@playwright/test");
const { GPU } = require("./gpu");

const PORT = 4173;

/**
 * A Chromium phone or tablet at its real pixel density.
 *
 * Playwright's usual device emulation (`deviceScaleFactor`) is not used for Chromium: under it,
 * Chromium reports a ResizeObserver `devicePixelContentBoxSize` equal to the CSS size, which no
 * real phone does. The game's window layer (winit) trusts that size, so the game would think the
 * screen is `devicePixelRatio` times smaller and draw its menus that much too big. A real device
 * scale factor and window size from launch flags, with no viewport emulation, report both sizes
 * correctly. `hasTouch` still makes `(hover: none) and (pointer: coarse)` match, as on a phone.
 */
function chromiumDevice(preset, { portrait = false } = {}) {
  const { width, height } = preset.viewport;
  const [windowWidth, windowHeight] = portrait
    ? [Math.min(width, height), Math.max(width, height)]
    : [width, height];
  return {
    browserName: "chromium",
    viewport: null,
    hasTouch: true,
    userAgent: preset.userAgent,
    launchOptions: {
      args: [
        ...GPU.args,
        `--force-device-scale-factor=${preset.deviceScaleFactor}`,
        `--window-size=${windowWidth},${windowHeight}`,
      ],
      env: GPU.env,
    },
  };
}

function metadata(preset, extra = {}) {
  const { width, height } = preset.viewport;
  return { width, height, deviceScaleFactor: preset.deviceScaleFactor, ...extra };
}

// The window size is a launch flag here, so each Chromium device also gets a portrait project
// (its own browser) for the portrait test. Two GPU browsers open at once under WSL stall the
// first one, so a test never launches a second browser itself.
const PORTRAIT = /@portrait/;
const chromiumProjects = [
  ["android-phone", devices["Pixel 7 landscape"]],
  ["android-tablet", devices["Galaxy Tab S9 landscape"]],
].flatMap(([name, preset]) => [
  {
    name,
    use: chromiumDevice(preset),
    grepInvert: PORTRAIT,
    metadata: metadata(preset, { touch: true }),
  },
  {
    name: `${name}-portrait`,
    use: chromiumDevice(preset, { portrait: true }),
    grep: PORTRAIT,
    metadata: metadata(preset, { touch: true, alreadyPortrait: true }),
  },
]);

const desktop = {
  name: "desktop",
  use: { ...devices["Desktop Chrome"], launchOptions: { args: GPU.args, env: GPU.env } },
  metadata: metadata(devices["Desktop Chrome"], { touch: false }),
};

// WebKit has no `devicePixelContentBoxSize`, so winit uses the CSS size times the pixel ratio and
// the usual emulation is right there.
const webkitProjects = [
  ["iphone", devices["iPhone 15 landscape"]],
  ["ipad", devices["iPad Pro 11 landscape"]],
].map(([name, preset]) => ({ name, use: { ...preset }, metadata: metadata(preset, { touch: true }) }));

module.exports = defineConfig({
  testDir: ".",
  // A full round takes about 30 seconds; a stalled page fails well before a whole run is lost.
  timeout: 90_000,
  // One more try in a fresh browser if a page stalls (rare on the CPU renderer; see gpu.js).
  retries: 1,
  expect: { timeout: 15_000 },
  // One browser at a time, so frame timing is not shared between games.
  workers: 1,
  fullyParallel: false,
  reporter: [["list"]],
  use: {
    baseURL: `http://127.0.0.1:${PORT}/`,
    // Each test starts clean; a cached service worker would hide a stale build.
    serviceWorkers: "block",
  },
  projects: [
    ...chromiumProjects,
    desktop,
    ...(process.env.DERBY_WEBKIT ? webkitProjects : []),
  ],
  webServer: {
    command: `python3 -m http.server ${PORT} --bind 127.0.0.1 --directory ../../target/e2e-dist`,
    url: `http://127.0.0.1:${PORT}/`,
    reuseExistingServer: true,
    timeout: 30_000,
    // The server logs every request; keep the test output readable.
    stderr: "ignore",
  },
});
