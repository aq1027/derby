// Smoke checks for phones, tablets and desktop (spec 006). The game draws everything on one
// canvas, so these tests tap screen positions and save screenshots; there are no DOM buttons.

const { test, expect } = require("./fixtures");
const path = require("path");
const { settingsLayout, titleSettingsButton } = require("./settings-layout");

const TOUCH_PRIMARY = "(hover: none) and (pointer: coarse)";

/** A screenshot normally takes under a second; a stalled GPU page (fixtures.js) fails fast and retries. */
const SHOT = { timeout: 15_000 };

/** A test that plays a whole round: its loop may take 150 seconds, with hits shown at Natural. */
const FULL_ROUND = 240_000;

/** Fails the test on any page error or console error; returns the list to check at the end. */
function watchProblems(page) {
  const problems = [];
  page.on("pageerror", (error) => problems.push(`page error: ${error.message}`));
  page.on("console", (message) => {
    if (message.type() === "error") problems.push(`console error: ${message.text()}`);
  });
  return problems;
}

/** Opens the game and waits until the title has finished drawing. */
async function openGame(page) {
  const problems = watchProblems(page);
  await page.goto("/");
  await expect(page.locator("canvas")).toBeVisible({ timeout: 60_000 });
  await expect(page.locator("#loading")).toBeHidden({ timeout: 60_000 });
  await waitForSettledCanvas(page);
  return problems;
}

/**
 * Waits until two screenshots a moment apart match, so the screen has finished drawing. Uses
 * page screenshots: element screenshots of the WebGL canvas can stall the page on the GPU.
 */
async function waitForSettledCanvas(page, { timeout = 45_000 } = {}) {
  const deadline = Date.now() + timeout;
  let previous = await page.screenshot({ ...SHOT, scale: "css" });
  while (Date.now() < deadline) {
    await page.waitForTimeout(750);
    const next = await page.screenshot({ ...SHOT, scale: "css" });
    if (next.equals(previous)) return next;
    previous = next;
  }
  return previous;
}

async function shot(page, testInfo, name) {
  const file = path.join(__dirname, "screenshots", testInfo.project.name, `${name}.png`);
  await page.screenshot({ ...SHOT, path: file });
  return file;
}

/**
 * Finds the filled yellow primary button (Start on the title, Play again on Results) in the
 * default theme, as a point in CSS pixels, or null. Yellow text is thin, so only long runs of
 * yellow along a row count as the button's fill. Done in the page so no image library is needed.
 */
async function findPrimaryButton(page) {
  const png = (await page.screenshot({ ...SHOT, scale: "css" })).toString("base64");
  return page.evaluate(async (data) => {
    const image = new Image();
    image.src = `data:image/png;base64,${data}`;
    await image.decode();
    const canvas = new OffscreenCanvas(image.width, image.height);
    const context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const { data: pixels, width, height } = context.getImageData(0, 0, image.width, image.height);
    const yellow = (i) => pixels[i] > 220 && pixels[i + 1] > 160 && pixels[i + 1] < 220 && pixels[i + 2] < 90;
    // Long yellow runs along each row, joined into blocks where runs on neighbouring rows overlap.
    const minRun = 40;
    const blocks = [];
    let previousRow = [];
    for (let y = 0; y < height; y++) {
      const row = [];
      let runStart = -1;
      for (let x = 0; x <= width; x++) {
        const isYellow = x < width && yellow((y * width + x) * 4);
        if (isYellow && runStart < 0) runStart = x;
        if (!isYellow && runStart >= 0) {
          if (x - runStart >= minRun) {
            const run = { start: runStart, end: x };
            const above = previousRow.find((other) => other.start < run.end && run.start < other.end);
            run.block = above ? above.block : blocks.push({ pixels: 0, sumX: 0, sumY: 0 }) - 1;
            const block = blocks[run.block];
            const length = run.end - run.start;
            block.pixels += length;
            block.sumX += ((run.start + run.end - 1) / 2) * length;
            block.sumY += y * length;
            row.push(run);
          }
          runStart = -1;
        }
      }
      previousRow = row;
    }
    // The biggest block is the button: larger than the score digits and the NEW BEST badge.
    const biggest = blocks.reduce((best, block) => (!best || block.pixels > best.pixels ? block : best), null);
    return biggest && biggest.pixels > 400
      ? { x: biggest.sumX / biggest.pixels, y: biggest.sumY / biggest.pixels }
      : null;
  }, png);
}

/** Taps the primary button, failing if there is none on screen. */
async function tapPrimaryButton(page) {
  const button = await findPrimaryButton(page);
  expect(button, "a yellow primary button on screen").not.toBeNull();
  await page.touchscreen.tap(button.x, button.y);
  return button;
}

/**
 * The page never scrolls or zooms, the canvas fills the visible screen, and the canvas is drawn
 * at the screen's full pixel density (so the game sees the real screen size).
 */
async function expectFullScreenNoScroll(page) {
  const layout = await page.evaluate(() => {
    const canvas = document.querySelector("canvas");
    const rect = canvas.getBoundingClientRect();
    return {
      canvas: { width: rect.width, height: rect.height },
      pixels: { width: canvas.width, height: canvas.height },
      ratio: window.devicePixelRatio,
      viewport: { width: window.innerWidth, height: window.innerHeight },
      scroll: { x: window.scrollX, y: window.scrollY },
      scrollHeight: document.scrollingElement.scrollHeight,
      zoom: window.visualViewport ? window.visualViewport.scale : 1,
    };
  });
  expect(layout.scroll).toEqual({ x: 0, y: 0 });
  expect(layout.zoom).toBe(1);
  expect(layout.scrollHeight).toBeLessThanOrEqual(layout.viewport.height);
  expect(layout.canvas.width).toBeCloseTo(layout.viewport.width, 0);
  expect(layout.canvas.height).toBeCloseTo(layout.viewport.height, 0);
  expect(Math.abs(layout.pixels.width - layout.canvas.width * layout.ratio)).toBeLessThanOrEqual(2);
  expect(Math.abs(layout.pixels.height - layout.canvas.height * layout.ratio)).toBeLessThanOrEqual(2);
}

test("the title fills the screen with no page scroll", async ({ page }, testInfo) => {
  const problems = await openGame(page);
  const touchPrimary = await page.evaluate((query) => matchMedia(query).matches, TOUCH_PRIMARY);
  expect(touchPrimary).toBe(testInfo.project.metadata.touch);
  await expectFullScreenNoScroll(page);
  await shot(page, testInfo, "title");
  expect(problems).toEqual([]);
});

test(
  "portrait shows the rotate message on phones and tablets only",
  { tag: "@portrait" },
  async ({ page }, testInfo) => {
    // Chromium phones and tablets run this in their own portrait project; others turn here.
    if (!testInfo.project.metadata.alreadyPortrait) {
      const { width, height } = page.viewportSize();
      await page.setViewportSize({ width: Math.min(width, height), height: Math.max(width, height) });
    }
    const problems = await openGame(page);
    const size = await page.evaluate(() => ({ width: innerWidth, height: innerHeight }));
    expect(size.height).toBeGreaterThan(size.width);
    await expectFullScreenNoScroll(page);
    await shot(page, testInfo, "portrait");
    expect(problems).toEqual([]);
  },
);

test("a full round by touch: Start, ten pitches swung in the swing half, Results, Play again", async ({
  page,
}, testInfo) => {
  test.skip(!testInfo.project.metadata.touch, "touch projects only");
  test.setTimeout(FULL_ROUND);
  const problems = await openGame(page);
  const { width, height } = page.viewportSize() ?? (await page.evaluate(() => ({ width: innerWidth, height: innerHeight })));
  // Right half swings by default (Touch zones: Left loads); stay clear of the top-right pause control.
  const swingAt = { x: width * 0.75, y: height * 0.6 };

  await tapPrimaryButton(page);
  await page.waitForTimeout(1_500);
  await shot(page, testInfo, "round-start");
  expect(await findPrimaryButton(page), "the title's Start button is gone").toBeNull();

  // Swing at every pitch until the round ends. A fresh browser has no saved best, so the first
  // finished round always writes `derby.record`: a cheap signal that Results is up, where
  // screenshots during play are slow with software rendering.
  const deadline = Date.now() + 150_000;
  let taps = 0;
  let record = null;
  while (Date.now() < deadline && !record) {
    await page.touchscreen.tap(swingAt.x, swingAt.y);
    taps++;
    await page.waitForTimeout(400);
    record = await page.evaluate(() => localStorage.getItem("derby.record"));
  }
  expect(record, `Results after ${taps} swing taps`).not.toBeNull();
  await waitForSettledCanvas(page);
  await shot(page, testInfo, "results");
  await expectFullScreenNoScroll(page);

  await tapPrimaryButton(page);
  await page.waitForTimeout(1_500);
  await shot(page, testInfo, "play-again");
  expect(await findPrimaryButton(page), "the Results' Play again button is gone").toBeNull();
  await expectFullScreenNoScroll(page);
  expect(problems).toEqual([]);
});

/** The settings v0.2.0 saved (version 5), less the difficulty; two are not at their defaults. */
const SAVED_BY_V0_2_0 = {
  schema_version: 5,
  sound_enabled: true,
  reduced_motion: null,
  theme: "ballpark",
  volume_percent: 40,
  ui_size: "medium",
  camera_shake: false,
  timing_meter: true,
  camera_view: "plate",
  touch_zones: "left_loads",
};

/** Opens the game with `settings` saved before, and lets a few pitches go; `name` starts each shot's. */
async function letPitchesGo(page, testInfo, settings, name) {
  await page.addInitScript((saved) => {
    if (!localStorage.getItem("derby.settings")) localStorage.setItem("derby.settings", saved);
  }, JSON.stringify(settings));
  const problems = await openGame(page);
  await shot(page, testInfo, `${name}-title`);

  if (testInfo.project.metadata.touch) await tapPrimaryButton(page);
  else await page.keyboard.press("Enter");
  // The box shows in full for a quarter of a second, then fades over half a second.
  await shot(page, testInfo, `${name}-zone-box`);
  // No swing: pitch after pitch is let go. Each one's review stays up for 1.2 of about 3.2 seconds,
  // so shots a little apart catch it whatever the screenshots cost.
  for (let index = 1; index <= 6; index++) {
    await page.waitForTimeout(600);
    await shot(page, testInfo, `${name}-let-go-${index}`);
  }
  return problems;
}

/**
 * The game saves only when a setting changes, so mute and unmute to see what it holds. Every
 * choice must be as it was saved before, with `expected` on top.
 */
async function expectSettingsKept(page, before, expected) {
  const saved = () => page.evaluate(() => JSON.parse(localStorage.getItem("derby.settings")));
  for (const sound of [false, true]) {
    await page.keyboard.press("m");
    await expect.poll(async () => (await saved()).sound_enabled).toBe(sound);
  }
  expect(await saved()).toEqual({ ...before, ...expected });
}

test("Medium, picked before: the title's picker, the strike zone box, and the review of a pitch let go", async ({
  page,
}, testInfo) => {
  const before = { ...SAVED_BY_V0_2_0, difficulty: "medium" };
  const problems = await letPitchesGo(page, testInfo, before, "medium");
  await expectSettingsKept(page, before, { schema_version: 8, camera_height: "middle", ball_flight: "natural", batter_hand: "right", pitcher_hand: "right" });
  expect(problems).toEqual([]);
});

test("Hard, picked before: pitches let go, then ten swings to the results and Hard's own best", async ({
  page,
}, testInfo) => {
  test.setTimeout(FULL_ROUND);
  const before = { ...SAVED_BY_V0_2_0, difficulty: "hard" };
  const problems = await letPitchesGo(page, testInfo, before, "hard");
  await expectSettingsKept(page, before, { schema_version: 8, camera_height: "middle", ball_flight: "natural", batter_hand: "right", pitcher_hand: "right" });
  const { width, height } = page.viewportSize() ?? (await page.evaluate(() => ({ width: innerWidth, height: innerHeight })));
  const deadline = Date.now() + 150_000;
  let swings = 0;
  let record = null;
  while (Date.now() < deadline && !record) {
    if (testInfo.project.metadata.touch) await page.touchscreen.tap(width * 0.75, height * 0.6);
    else await page.keyboard.press("Space");
    swings++;
    await page.waitForTimeout(400);
    // Early in the round, a few looks at what a swing in Hard reads as.
    if (swings % 5 === 0 && swings <= 20) await shot(page, testInfo, `hard-swing-${swings / 5}`);
    record = await page.evaluate(() => localStorage.getItem("derby.record.hard"));
  }
  expect(record, `Results after ${swings} swing presses`).not.toBeNull();
  expect(await page.evaluate(() => localStorage.getItem("derby.record")), "Starter's best").toBeNull();
  await waitForSettledCanvas(page);
  await shot(page, testInfo, "hard-results");
  expect(problems).toEqual([]);
});

for (const height of ["high", "middle", "low"]) {
  test(`the camera height ${height}, saved before: pitches let go`, async ({ page }, testInfo) => {
    const before = { ...SAVED_BY_V0_2_0, schema_version: 6, difficulty: "medium", camera_height: height };
    const problems = await letPitchesGo(page, testInfo, before, `height-${height}`);
    await expectSettingsKept(page, before, { schema_version: 8, ball_flight: "natural", batter_hand: "right", pitcher_hand: "right" });
    expect(problems).toEqual([]);
  });
}

// Spec 010: loading and pauses (contracts/loading-and-pauses.md).

/** The MISS callout's color in the default theme (`TimingColors::miss` in src/presentation/theme.rs). */
const MISS_COLOR = [255, 128, 140];
/** More pixels of it than this at the top of the screen is the MISS callout: about 1,900 at 1280x720. */
const MISS_PIXELS = 200;

/** How many pixels in the top quarter of the screen, where the callout is, have the MISS color. */
async function pixelsOfMiss(page) {
  const png = (await page.screenshot({ ...SHOT, scale: "css" })).toString("base64");
  return page.evaluate(
    async ({ data, color }) => {
      const image = new Image();
      image.src = `data:image/png;base64,${data}`;
      await image.decode();
      const canvas = new OffscreenCanvas(image.width, image.height);
      const context = canvas.getContext("2d");
      context.drawImage(image, 0, 0);
      const { data: pixels } = context.getImageData(0, 0, image.width, Math.ceil(image.height / 4));
      let count = 0;
      for (let i = 0; i < pixels.length; i += 4) {
        const near = [0, 1, 2].every((channel) => Math.abs(pixels[i + channel] - color[channel]) <= 12);
        if (near) count++;
      }
      return count;
    },
    { data: png, color: MISS_COLOR },
  );
}

/** Notes, in the page, what the loading screen does, from before the game's own code runs. */
async function watchLoading(page) {
  await page.addInitScript(() => {
    window.loadingSeen = { coveredCanvas: false, message: "", frames: [] };
    const look = (now) => {
      const loading = document.getElementById("loading");
      const shown = loading && getComputedStyle(loading).display !== "none";
      if (shown && document.querySelector("canvas")) {
        const on = document.elementFromPoint(innerWidth / 2, innerHeight / 2);
        window.loadingSeen.coveredCanvas = loading.contains(on);
        window.loadingSeen.message = document.getElementById("loading-message").textContent;
      }
      window.loadingSeen.frames.push(now);
      requestAnimationFrame(look);
    };
    requestAnimationFrame(look);
  });
}

test("the loading screen covers the game until a Start works", async ({ page }, testInfo) => {
  const problems = watchProblems(page);
  await watchLoading(page);
  await page.goto("/");
  await expect(page.locator("html[data-ready]")).toBeAttached({ timeout: 60_000 });
  // At once, with no wait for the title to settle.
  if (testInfo.project.metadata.touch) await tapPrimaryButton(page);
  else await page.keyboard.press("Enter");
  await expect(page.locator("#loading")).toBeHidden();
  const seen = await page.evaluate(() => window.loadingSeen);
  expect(seen.coveredCanvas).toBe(true);
  expect(seen.message).toBe("Getting the field ready...");
  await expect.poll(() => findPrimaryButton(page), "the title's Start button goes").toBeNull();
  expect(problems).toEqual([]);
});

test("the first swing and the first change of camera are as smooth as the second", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  await watchLoading(page);
  const problems = await openGame(page);
  /** The longest time between two frames in the moments after pressing `key`. */
  const longestAfter = async (key) => {
    const from = await page.evaluate(() => performance.now());
    await page.keyboard.press(key);
    await page.waitForTimeout(1_200);
    return page.evaluate((from) => {
      const frames = window.loadingSeen.frames.filter((at) => at >= from - 100);
      return Math.max(...frames.slice(1).map((at, index) => at - frames[index]));
    }, from);
  };
  const cameras = [await longestAfter("c"), await longestAfter("c")];
  await page.keyboard.press("Enter");
  // Swings as the first two pitches cross the plate: about 1.8 seconds after Start, then after the
  // first one's result.
  await page.waitForTimeout(1_810);
  const swings = [await longestAfter("Space")];
  const missed = [await pixelsOfMiss(page)];
  await page.waitForTimeout(3_500);
  swings.push(await longestAfter("Space"));
  missed.push(await pixelsOfMiss(page));
  console.log(
    `longest frame: cameras ${cameras.map(Math.round)}, swings ${swings.map(Math.round)}; MISS pixels ${missed}`,
  );
  // A miss brings none of what a hit shows for the first time, so it would prove nothing.
  expect(missed[0], "the first swing hits the ball").toBeLessThan(MISS_PIXELS);
  expect(cameras[0]).toBeLessThanOrEqual(cameras[1] + 50);
  expect(swings[0]).toBeLessThanOrEqual(swings[1] + 50);
  expect(problems).toEqual([]);
});

test("a sound that does not load shows the game's own failure screen", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  await page.route("**/contact.wav", (route) => route.abort());
  await page.goto("/");
  await expect(page.locator("html[data-ready]")).toBeAttached({ timeout: 60_000 });
  await expect(page.locator("#loading")).toBeHidden();
  await waitForSettledCanvas(page);
  await shot(page, testInfo, "load-failure");
  expect(await findPrimaryButton(page), "a Retry button").not.toBeNull();
  // The retry works once the sound is there.
  await page.unroute("**/contact.wav");
  const retry = await findPrimaryButton(page);
  await page.mouse.click(retry.x, retry.y);
  await page.waitForTimeout(2_000);
  await shot(page, testInfo, "load-failure-retried");
  await page.keyboard.press("Enter");
  await expect.poll(() => findPrimaryButton(page), "the round starts").toBeNull();
});

test("a game that does not download shows the page's failure message", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  await page.route("**/*.wasm", (route) => route.abort());
  await page.goto("/");
  await expect(page.locator("#retry")).toBeVisible({ timeout: 60_000 });
  await expect(page.locator("#loading-heading")).toHaveText("Couldn't load the game");
  await expect(page.locator("#starting-bar")).toBeHidden();
  await shot(page, testInfo, "download-failure");
  await page.unroute("**/*.wasm");
  await page.locator("#retry").click();
  await expect(page.locator("html[data-ready]")).toBeAttached({ timeout: 60_000 });
});

// Spec 010: one download, offline play and updates (FR-020, SC-011). The test has its own server, so
// it can count what is asked of it, go off and publish a newer build, and its browser keeps a profile
// on disk, as a visitor's does. DERBY_DIST serves other files, e.g. v0.3.0's, which must fail.

/** Where the built game is. */
const DIST = process.env.DERBY_DIST ?? path.join(__dirname, "../../target/e2e-dist");
/**
 * Trunk's hashed names: `derby-<hash>.js`, `derby-<hash>_bg.wasm`, `initializer-<hash>.js`. The hash
 * is a 64-bit number in hex without leading zeros, so it can be shorter than 16 digits.
 */
const HASHED = /-([0-9a-f]{1,16})(?=(?:_bg)?\.(?:js|wasm)\b)/g;
const TYPES = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".wasm": "application/wasm",
  ".webmanifest": "application/manifest+json",
  ".png": "image/png",
  ".wav": "audio/wav",
  ".ttf": "font/ttf",
};

/** A hashed name as the newer build has it. */
const renamed = (name) => name.replace(HASHED, (_, hash) => `-${[...hash].reverse().join("")}`);

/**
 * Serves `DIST` as GitHub Pages does (cached for ten minutes) and lists every path asked for. Build 2
 * is a newer deploy: the same files under new hashed names, the old names gone, and its own cache name
 * stamped in the offline worker, as the deploy workflow stamps each release's.
 */
async function startGameServer() {
  const http = require("http");
  const fs = require("fs");
  const state = { up: true, build: 1, asked: [] };
  const server = http.createServer((request, response) => {
    if (!state.up) return request.socket.destroy();
    let name = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
    if (name.endsWith("/")) name += "index.html";
    state.asked.push(name);
    // Renaming twice gives the name back: a new name is the old file, and an old name is not found.
    const file = state.build === 2 ? renamed(name) : name;
    const full = path.join(DIST, file);
    if (!full.startsWith(DIST) || !fs.existsSync(full) || fs.statSync(full).isDirectory()) {
      response.writeHead(404);
      return response.end();
    }
    let body = fs.readFileSync(full);
    if (file.endsWith("index.html") && state.build === 2) {
      body = renamed(body.toString());
    }
    if (file.endsWith("service-worker.js")) {
      body = body.toString().replace(/const CACHE_VERSION = "[^"]*";/, `const CACHE_VERSION = "build${state.build}";`);
    }
    response.writeHead(200, {
      "content-type": TYPES[path.extname(file)] ?? "application/octet-stream",
      "cache-control": "max-age=600",
    });
    response.end(body);
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  state.url = `http://127.0.0.1:${server.address().port}/`;
  state.close = () => {
    server.closeAllConnections();
    return new Promise((resolve) => server.close(resolve));
  };
  return state;
}

/** The offline copies the page's browser holds: cache name to the paths in it. */
function offlineCopies(page) {
  return page.evaluate(async () => {
    const copies = {};
    for (const name of await caches.keys()) {
      const requests = await (await caches.open(name)).keys();
      copies[name] = requests.map((request) => new URL(request.url).pathname);
    }
    return copies;
  });
}

/** The `.wasm` the page runs, by the name it was asked for. */
function wasmInUse(page) {
  return page.evaluate(() =>
    performance
      .getEntriesByType("resource")
      .map((entry) => new URL(entry.name).pathname)
      .filter((name) => name.endsWith(".wasm")),
  );
}

/** Opens the game (whichever loading screen it has), checks the title is up, and starts a round. */
async function openAndStart(page) {
  await page.goto("/");
  await expect(page.locator("canvas")).toBeVisible({ timeout: 60_000 });
  await expect(page.locator("#loading")).toBeHidden({ timeout: 60_000 });
  await waitForSettledCanvas(page);
  expect(await findPrimaryButton(page), "the title's Start button").not.toBeNull();
  await page.keyboard.press("Enter");
  await expect.poll(() => findPrimaryButton(page), "the round starts").toBeNull();
}

test("a first visit downloads the game once, it then plays offline, and a newer build replaces it", async ({
  playwright,
}, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  test.setTimeout(FULL_ROUND);
  const server = await startGameServer();
  // No `page` from fixtures.js, so this is the only browser open (playwright.config.js).
  const options = testInfo.project.use;
  const browser = await playwright.chromium.launchPersistentContext(testInfo.outputPath("profile"), {
    ...options.launchOptions,
    baseURL: server.url,
    viewport: options.viewport,
    serviceWorkers: "allow",
  });
  try {
    const page = browser.pages()[0] ?? (await browser.newPage());
    const problems = watchProblems(page);
    const wasmAsked = () => server.asked.filter((name) => name.endsWith(".wasm"));
    /** Waits until the offline copy is one cache, of `build`, holding `wasm`. */
    const copied = async (build, wasm) => {
      await expect
        .poll(async () => Object.keys(await offlineCopies(page)), { timeout: 60_000, message: "the offline copy" })
        .toEqual([`derby-build${build}`]);
      await expect.poll(async () => (await offlineCopies(page))[`derby-build${build}`]).toContain(wasm);
    };

    // First visit.
    await openAndStart(page);
    const [firstWasm] = await wasmInUse(page);
    await copied(1, firstWasm);
    expect(wasmAsked(), "a first visit asks for the game once").toEqual([firstWasm]);

    // Offline.
    server.up = false;
    await openAndStart(page);
    expect(await wasmInUse(page)).toEqual([firstWasm]);

    // A newer build. The browser may show the page it has for ten minutes, as from GitHub Pages, but
    // the offline worker is checked on every visit: it fetches the newer build and drops the old one.
    server.up = true;
    server.build = 2;
    server.asked = [];
    await openAndStart(page);
    const secondWasm = renamed(firstWasm);
    await copied(2, secondWasm);
    expect((await offlineCopies(page))["derby-build2"]).not.toContain(firstWasm);
    expect(wasmAsked(), "an update asks for the game once").toEqual([secondWasm]);

    // Offline again: the newer build is played.
    server.up = false;
    await openAndStart(page);
    expect(await wasmInUse(page)).toEqual([secondWasm]);
    expect(problems).toEqual([]);
  } finally {
    await browser.close();
    await server.close();
  }
});

// --- Spec 011 User Story 4: Settings in tabs (T034) ---------------------------------------------

/** What the game has saved, or null before its first save. */
const savedSettings = (page) => page.evaluate(() => JSON.parse(localStorage.getItem("derby.settings") || "null"));

/** A key press, then a moment for the game to draw a frame (software drawing can be slow). */
async function key(page, name) {
  await page.keyboard.press(name, { delay: 40 });
  await page.waitForTimeout(250);
}

/** A click or a tap at `point`. */
async function pressAt(page, point, touch) {
  if (touch) await page.touchscreen.tap(point.x, point.y);
  else await page.mouse.click(point.x, point.y);
}

/** Waits for Settings to show tab `index` (0 General, 1 Video, 2 Audio) and returns its buttons. */
async function settingsOnTab(page, index) {
  let layout;
  await expect
    .poll(async () => (layout = await settingsLayout(page)).shown, { message: `Settings shows tab ${index}` })
    .toBe(index);
  return layout;
}

/** Waits for one of `fields` to be saved with a value other than the one in `before`. */
async function expectSavedChange(page, before, fields) {
  await expect
    .poll(async () => {
      const saved = await savedSettings(page);
      return fields.some((field) => saved && saved[field] !== (before ?? {})[field]);
    }, { message: `a change to ${fields.join(" or ")} is saved` })
    .toBe(true);
}

/** Each tab's rows: steppers and toggles, in order (General's Touch zones only with touch). */
function tabControls(touch) {
  const general = ["stepper", "stepper", "stepper", "toggle"];
  if (touch) general.push("stepper");
  return [general, ["stepper", "stepper", "stepper", "toggle", "stepper"], ["stepper"]];
}

/**
 * By mouse or touch: Settings from the title, each tab picked by its button with every row, both
 * buttons and the tabs on the screen, a row changed in each (Batter, Camera, Volume) and saved at
 * once, then Back to the title.
 */
async function settingsTabsByPointer(page, testInfo, touch, name) {
  const kinds = tabControls(touch);
  const settings = await titleSettingsButton(page);
  expect(settings, "the title's Settings button").not.toBeNull();
  await pressAt(page, settings, touch);
  let layout = await settingsOnTab(page, 0);
  const changes = [
    { row: 0, fields: ["batter_hand"] },
    { row: 2, fields: ["camera_view", "camera_height"] },
    { row: 0, fields: ["volume_percent"] },
  ];
  for (const [index, change] of changes.entries()) {
    if (index > 0) {
      await pressAt(page, layout.tabs[index], touch);
      layout = await settingsOnTab(page, index);
    }
    expect(layout.controls.map((control) => control.kind), `tab ${index}'s rows`).toEqual(kinds[index]);
    expect(layout.back, "Back on the screen").not.toBeNull();
    expect(layout.restore, "Restore defaults on the screen").not.toBeNull();
    await shot(page, testInfo, `${name}-tab-${index}`);
    const before = await savedSettings(page);
    await pressAt(page, layout.controls[change.row].next, touch);
    await expectSavedChange(page, before, change.fields);
  }
  await pressAt(page, layout.back, touch);
  await expect.poll(async () => (await settingsLayout(page)).tabs, { message: "Back leaves Settings" }).toBeNull();
  expect(await titleSettingsButton(page), "the title is back").not.toBeNull();
}

test("Settings in tabs: each tab fits, a row changes in each, and Back leaves, by keyboard, mouse or touch", async ({
  page,
}, testInfo) => {
  test.setTimeout(240_000);
  const touch = testInfo.project.metadata.touch;
  const problems = await openGame(page);
  if (touch) {
    await settingsTabsByPointer(page, testInfo, true, "tabs-touch");
    expect(problems).toEqual([]);
    return;
  }

  // By keyboard: Tab from Start to Settings; Settings opens on the General tab's button.
  await key(page, "Tab");
  await key(page, "Enter");
  await settingsOnTab(page, 0);
  // General, Video, Audio, then the rows: three Tabs reach Batter.
  for (let i = 0; i < 3; i++) await key(page, "Tab");
  let before = await savedSettings(page);
  await key(page, "ArrowRight");
  await expectSavedChange(page, before, ["batter_hand"]);
  // Back up past Audio to Video and show it; then Audio, Theme, Interface size, Camera.
  await key(page, "Shift+Tab");
  await key(page, "Shift+Tab");
  await key(page, "Enter");
  await settingsOnTab(page, 1);
  for (let i = 0; i < 4; i++) await key(page, "Tab");
  before = await savedSettings(page);
  await key(page, "ArrowRight");
  await expectSavedChange(page, before, ["camera_view", "camera_height"]);
  // Back up past Interface size and Theme to Audio and show it; Volume is next.
  for (let i = 0; i < 3; i++) await key(page, "Shift+Tab");
  await key(page, "Enter");
  const audio = await settingsOnTab(page, 2);
  expect(audio.controls.map((control) => control.kind)).toEqual(tabControls(false)[2]);
  await shot(page, testInfo, "tabs-keyboard-audio");
  await key(page, "Tab");
  before = await savedSettings(page);
  await key(page, "ArrowRight");
  await expectSavedChange(page, before, ["volume_percent"]);
  // Volume, then Back.
  await key(page, "Tab");
  await key(page, "Enter");
  await expect.poll(async () => (await settingsLayout(page)).tabs, { message: "Back leaves Settings" }).toBeNull();

  // By mouse, in a new visit (Settings opens on General again).
  await page.reload();
  await expect(page.locator("#loading")).toBeHidden({ timeout: 60_000 });
  await waitForSettledCanvas(page);
  await settingsTabsByPointer(page, testInfo, false, "tabs-mouse");
  expect(problems).toEqual([]);
});
