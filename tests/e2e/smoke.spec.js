// Smoke checks for phones, tablets and desktop (spec 006). The game draws everything on one
// canvas, so these tests tap screen positions and save screenshots; there are no DOM buttons.

const { test, expect } = require("./fixtures");
const path = require("path");
const { inkIn, pauseMenuButtons, settingsLayout, titleSettingsButton } = require("./settings-layout");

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
  // finished round always writes `derby.record.park`: a cheap signal that Results is up, where
  // screenshots during play are slow with software rendering.
  const deadline = Date.now() + 150_000;
  let taps = 0;
  let record = null;
  while (Date.now() < deadline && !record) {
    await page.touchscreen.tap(swingAt.x, swingAt.y);
    taps++;
    await page.waitForTimeout(400);
    record = await page.evaluate(() => localStorage.getItem("derby.record.park"));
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

/** What a save from before version 10 gets when it is read: a blue batter in the light skin tone (spec 013). */
const VERSION_10 = { schema_version: 10, team_color: "blue", skin_tone: "light" };

/** What a save from before version 9 gets: the natural wood bat too (spec 012). */
const VERSION_9 = {
  bat: "wood",
  wood_color: "natural",
  aluminum_color: "silver",
  aluminum_shape: "one_piece",
  ...VERSION_10,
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
  await expectSettingsKept(page, before, { ...VERSION_9, camera_height: "middle", ball_flight: "natural", batter_hand: "right", pitcher_hand: "right" });
  expect(problems).toEqual([]);
});

test("Hard, picked before: pitches let go, then ten swings to the results and Hard's own best", async ({
  page,
}, testInfo) => {
  test.setTimeout(FULL_ROUND);
  // Bests set on the old fence are kept, and a round on the real one starts a new best (spec 014 FR-009).
  await page.addInitScript((bests) => {
    for (const [name, best] of Object.entries(bests)) localStorage.setItem(name, JSON.stringify(best));
  }, BESTS_BY_V0_4_0);
  const before = { ...SAVED_BY_V0_2_0, difficulty: "hard" };
  const problems = await letPitchesGo(page, testInfo, before, "hard");
  await expectSettingsKept(page, before, { ...VERSION_9, camera_height: "middle", ball_flight: "natural", batter_hand: "right", pitcher_hand: "right" });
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
    record = await page.evaluate(() => localStorage.getItem("derby.record.park.hard"));
  }
  expect(record, `Results after ${swings} swing presses`).not.toBeNull();
  expect(await page.evaluate(() => localStorage.getItem("derby.record.park")), "Starter's best").toBeNull();
  for (const [name, best] of Object.entries(BESTS_BY_V0_4_0)) {
    expect(await page.evaluate((name) => localStorage.getItem(name), name), name).toBe(JSON.stringify(best));
  }
  await waitForSettledCanvas(page);
  await shot(page, testInfo, "hard-results");
  expect(problems).toEqual([]);
});

for (const height of ["high", "middle", "low"]) {
  test(`the camera height ${height}, saved before: pitches let go`, async ({ page }, testInfo) => {
    const before = { ...SAVED_BY_V0_2_0, schema_version: 6, difficulty: "medium", camera_height: height };
    const problems = await letPitchesGo(page, testInfo, before, `height-${height}`);
    await expectSettingsKept(page, before, { ...VERSION_9, ball_flight: "natural", batter_hand: "right", pitcher_hand: "right" });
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

/** The longest time between two frames from `from` (a `performance.now()`) until now. */
function longestFrameSince(page, from) {
  return page.evaluate((from) => {
    const frames = window.loadingSeen.frames.filter((at) => at >= from - 100);
    return Math.max(...frames.slice(1).map((at, index) => at - frames[index]));
  }, from);
}

/** The longest time between two frames in the moments after pressing `key`. */
async function longestAfter(page, key) {
  const from = await page.evaluate(() => performance.now());
  await page.keyboard.press(key);
  await page.waitForTimeout(1_200);
  return longestFrameSince(page, from);
}

/** Milliseconds from Start to Starter's fastball at the plate: the windup's 1.25 s and its 0.65, less a press's delay. */
const TO_THE_PLATE = 1_860;

/**
 * Starts a round with Enter and swings at its first two pitches as they cross the plate: about 2
 * seconds after Start, then after the first one's result. Returns the longest frame of each pitch
 * on its way and of each swing, and each swing's MISS pixels.
 */
async function firstTwoPitches(page) {
  const longest = { pitches: [], swings: [], missed: [] };
  const now = () => page.evaluate(() => performance.now());
  let from = await now();
  await page.keyboard.press("Enter");
  await page.waitForTimeout(TO_THE_PLATE);
  longest.pitches.push(await longestFrameSince(page, from));
  longest.swings.push(await longestAfter(page, "Space"));
  longest.missed.push(await pixelsOfMiss(page));
  await page.waitForTimeout(1_690);
  from = await now();
  await page.waitForTimeout(TO_THE_PLATE);
  longest.pitches.push(await longestFrameSince(page, from));
  longest.swings.push(await longestAfter(page, "Space"));
  longest.missed.push(await pixelsOfMiss(page));
  return longest;
}

test("the first swing and the first change of camera are as smooth as the second", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  await watchLoading(page);
  const problems = await openGame(page);
  const cameras = [await longestAfter(page, "c"), await longestAfter(page, "c")];
  const { swings, missed } = await firstTwoPitches(page);
  console.log(
    `longest frame: cameras ${cameras.map(Math.round)}, swings ${swings.map(Math.round)}; MISS pixels ${missed}`,
  );
  // A miss brings none of what a hit shows for the first time, so it would prove nothing.
  expect(missed[0], "the first swing hits the ball").toBeLessThan(MISS_PIXELS);
  expect(cameras[0]).toBeLessThanOrEqual(cameras[1] + 50);
  expect(swings[0]).toBeLessThanOrEqual(swings[1] + 50);
  expect(problems).toEqual([]);
});

// Spec 011 T024 (SC-004, FR-011): nothing about the left-handers is seen for the first time mid-pitch.
test("after switching both hands to Left, the first pitch and swing are as smooth as the second", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  await watchLoading(page);
  const problems = await openGame(page);
  await bothHandsByKeyboard(page, "left");
  await key(page, "Escape");
  await expect.poll(async () => (await settingsLayout(page)).tabs, { message: "Escape leaves Settings" }).toBeNull();
  // Focus is back on the title's Settings button; Start is the stop before it.
  await key(page, "Shift+Tab");
  const { pitches, swings, missed } = await firstTwoPitches(page);
  console.log(
    `left-handers' longest frame: pitches ${pitches.map(Math.round)}, swings ${swings.map(Math.round)}; MISS pixels ${missed}`,
  );
  expect(missed[0], "the first swing hits the ball").toBeLessThan(MISS_PIXELS);
  expect(pitches[0]).toBeLessThanOrEqual(pitches[1] + 50);
  expect(swings[0]).toBeLessThanOrEqual(swings[1] + 50);
  expect(problems).toEqual([]);
});

test("a sound that does not load shows the game's own failure screen", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  await page.route("**/wood_hit.wav", (route) => route.abort());
  await page.goto("/");
  await expect(page.locator("html[data-ready]")).toBeAttached({ timeout: 60_000 });
  await expect(page.locator("#loading")).toBeHidden();
  await waitForSettledCanvas(page);
  await shot(page, testInfo, "load-failure");
  expect(await findPrimaryButton(page), "a Retry button").not.toBeNull();
  // The retry works once the sound is there.
  await page.unroute("**/wood_hit.wav");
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
  // The game reads Shift as it is when the frame is drawn, so Shift stays down until Tab is seen,
  // as a player's finger does: let go in the same slow frame, Shift+Tab would count as Tab.
  const shifted = name.startsWith("Shift+");
  if (shifted) await page.keyboard.down("Shift");
  await page.keyboard.press(shifted ? name.slice("Shift+".length) : name, { delay: 40 });
  await page.waitForTimeout(250);
  if (shifted) await page.keyboard.up("Shift");
}

/** A click or a tap at `point`. */
async function pressAt(page, point, touch) {
  if (touch) await page.touchscreen.tap(point.x, point.y);
  else await page.mouse.click(point.x, point.y);
}

/** The tabs' places in the tab line. */
const [GENERAL, CUSTOMIZATION, VIDEO, AUDIO] = [0, 1, 2, 3];

/** Waits for Settings to show tab `index` and returns its buttons. */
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

/**
 * Each tab's rows: steppers and toggles, in order (General's Touch zones only with touch,
 * Customization's Bat shape only for an aluminum `bat`).
 */
function tabControls(touch, bat = "wood") {
  const general = ["stepper", "stepper", "stepper", "toggle"];
  if (touch) general.push("stepper");
  const customization = ["stepper", "stepper"];
  if (bat === "aluminum") customization.push("stepper");
  customization.push("stepper", "stepper");
  return [general, customization, ["stepper", "stepper", "stepper", "toggle", "stepper"], ["stepper"]];
}

/**
 * By mouse or touch: Settings from the title, each tab picked by its button with every row, both
 * buttons and the tabs on the screen, a row changed in each (Batter, Bat, Camera, Volume) and saved
 * at once, then Back to the title.
 */
async function settingsTabsByPointer(page, testInfo, touch, name) {
  const kinds = tabControls(touch);
  const settings = await titleSettingsButton(page);
  expect(settings, "the title's Settings button").not.toBeNull();
  await pressAt(page, settings, touch);
  let layout = await settingsOnTab(page, GENERAL);
  const changes = [
    { row: 0, fields: ["batter_hand"] },
    { row: 0, fields: ["bat"] },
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
  await settingsOnTab(page, GENERAL);
  // The four tabs, then the rows: four Tabs reach Batter.
  for (let i = 0; i < 4; i++) await key(page, "Tab");
  let before = await savedSettings(page);
  await key(page, "ArrowRight");
  await expectSavedChange(page, before, ["batter_hand"]);
  // Back up past Audio to Video and show it; then Audio, Theme, Interface size, Camera.
  await key(page, "Shift+Tab");
  await key(page, "Shift+Tab");
  await key(page, "Enter");
  await settingsOnTab(page, VIDEO);
  for (let i = 0; i < 4; i++) await key(page, "Tab");
  before = await savedSettings(page);
  await key(page, "ArrowRight");
  await expectSavedChange(page, before, ["camera_view", "camera_height"]);
  // Back up past Interface size and Theme to Audio and show it; Volume is next.
  for (let i = 0; i < 3; i++) await key(page, "Shift+Tab");
  await key(page, "Enter");
  const audio = await settingsOnTab(page, AUDIO);
  expect(audio.controls.map((control) => control.kind)).toEqual(tabControls(false)[AUDIO]);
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

// --- Spec 011 User Story 3: the choice is kept (T023) -------------------------------------------

/**
 * Which side of the plate the batter stands on in the plate view, by the color of their shirt and
 * cap ("blue" or "purple"): "left" of the screen for a right-hander, "right" for a left-hander, null
 * if not seen.
 */
async function batterSide(page, team = "blue") {
  const png = (await page.screenshot({ ...SHOT, scale: "css" })).toString("base64");
  const blue = await page.evaluate(async ({ data, team }) => {
    const image = new Image();
    image.src = `data:image/png;base64,${data}`;
    await image.decode();
    const canvas = new OffscreenCanvas(image.width, image.height);
    const context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const { data: pixels, width } = context.getImageData(0, 0, image.width, image.height);
    const sides = { left: 0, right: 0, all: pixels.length / 4 };
    for (let i = 0; i < pixels.length; i += 4) {
      const [r, g, b] = [pixels[i], pixels[i + 1], pixels[i + 2]];
      const worn = team === "blue" ? b > 130 && b > 2 * r && b > 1.8 * g : b > 70 && b > 1.3 * r && r > 1.4 * g;
      if (worn) sides[(i / 4) % width < width / 2 ? "left" : "right"]++;
    }
    return sides;
  }, { data: png, team });
  if (blue.left + blue.right < 0.002 * blue.all) return null;
  return blue.left > blue.right ? "left" : "right";
}

/** Waits until the batter is seen, on `side` of the screen. */
async function expectBatterOn(page, side, message, team = "blue") {
  await expect.poll(() => batterSide(page, team), { message }).toBe(side);
}

/** Opens Settings from the title by keyboard and sets both hands, saved at once. */
async function bothHandsByKeyboard(page, hand) {
  await key(page, "Tab");
  await key(page, "Enter");
  await settingsOnTab(page, GENERAL);
  // The four tabs, then Batter and Pitcher.
  for (let i = 0; i < 4; i++) await key(page, "Tab");
  for (const field of ["batter_hand", "pitcher_hand"]) {
    await key(page, "ArrowRight");
    await expect.poll(async () => (await savedSettings(page))?.[field], { message: `${field} saved` }).toBe(hand);
    await key(page, "Tab");
  }
}

/** With Settings on General, presses Batter's and Pitcher's `arrow`, which saves `hand` at once. */
async function bothHandsByPointer(page, arrow, hand, touch) {
  const { controls } = await settingsOnTab(page, GENERAL);
  for (const [row, field] of ["batter_hand", "pitcher_hand"].entries()) {
    await pressAt(page, controls[row][arrow], touch);
    await expect.poll(async () => (await savedSettings(page))?.[field], { message: `${field} saved` }).toBe(hand);
  }
}

async function reloadGame(page) {
  await page.reload();
  await expect(page.locator("#loading")).toBeHidden({ timeout: 60_000 });
  await waitForSettledCanvas(page);
}

async function startRound(page, touch) {
  if (touch) await tapPrimaryButton(page);
  else await page.keyboard.press("Enter");
}

test("the hands picked by key, click or tap are kept after a reload", async ({ page }, testInfo) => {
  test.setTimeout(240_000);
  const touch = testInfo.project.metadata.touch;
  const problems = await openGame(page);
  if (!touch) {
    await bothHandsByKeyboard(page, "left");
    await reloadGame(page);
    await expectSettingsKept(page, await savedSettings(page), { batter_hand: "left", pitcher_hand: "left" });
  }
  await pressAt(page, await titleSettingsButton(page), touch);
  if (!touch) await bothHandsByPointer(page, "previous", "right", touch);
  await bothHandsByPointer(page, "next", "left", touch);
  await shot(page, testInfo, "hands-left");

  await reloadGame(page);
  // Muting and unmuting saves what the game read, not what was already in the browser.
  await expectSettingsKept(page, await savedSettings(page), { batter_hand: "left", pitcher_hand: "left" });
  await startRound(page, touch);
  await expectBatterOn(page, "right", "a left-handed batter after the reload");
  await shot(page, testInfo, "hands-left-round");
  expect(problems).toEqual([]);
});

/** What v0.4.0 saved (version 7), and its best scores; few of the settings are at their defaults. */
const SAVED_BY_V0_4_0 = {
  schema_version: 7,
  sound_enabled: true,
  reduced_motion: false,
  theme: "ballpark",
  volume_percent: 40,
  ui_size: "small",
  camera_shake: false,
  timing_meter: false,
  camera_view: "plate",
  camera_height: "low",
  ball_flight: "turbo",
  touch_zones: "right_loads",
  difficulty: "medium",
};
const BESTS_BY_V0_4_0 = {
  "derby.record": { schema_version: 1, score: 2150, home_runs: 5, longest_hit: 441.5 },
  "derby.record.medium": { schema_version: 1, score: 1320, home_runs: 3, longest_hit: 418.0 },
  "derby.record.hard": { schema_version: 1, score: 640, home_runs: 1, longest_hit: 402.25 },
};

/**
 * Opens the game with `settings` and `bests` saved by an older version: every field must be kept with
 * `added` on top, the batter must stand on `side` of the screen, and every best score must be kept.
 */
async function olderSaveIsKept(page, testInfo, { settings, bests, added, side, name }) {
  const touch = testInfo.project.metadata.touch;
  await page.addInitScript((saved) => {
    if (localStorage.getItem("derby.settings")) return;
    for (const [name, value] of Object.entries(saved)) localStorage.setItem(name, JSON.stringify(value));
  }, { "derby.settings": settings, ...bests });
  const problems = await openGame(page);
  await shot(page, testInfo, `${name}-title`);
  await expectSettingsKept(page, settings, added);
  await startRound(page, touch);
  await expectBatterOn(page, side, "the batter's side, as before");
  await shot(page, testInfo, `${name}-round`);
  for (const [name, best] of Object.entries(bests)) {
    expect(await page.evaluate((name) => JSON.parse(localStorage.getItem(name)), name), name).toEqual(best);
  }
  expect(problems).toEqual([]);
}

test("a v0.4.0 save opens right against right, with every setting and best score kept", async ({
  page,
}, testInfo) => {
  await olderSaveIsKept(page, testInfo, {
    settings: SAVED_BY_V0_4_0,
    bests: BESTS_BY_V0_4_0,
    added: { ...VERSION_9, batter_hand: "right", pitcher_hand: "right" },
    side: "left",
    name: "v0-4-0",
  });
});

/** What v0.5.0 saved (version 8), with a left-handed batter. */
const SAVED_BY_V0_5_0 = { ...SAVED_BY_V0_4_0, schema_version: 8, batter_hand: "left", pitcher_hand: "right" };

// Spec 012 T006 (FR-014): the bat is new, and nothing else changes.
test("a v0.5.0 save opens with the natural wood bat, with every setting and best score kept", async ({
  page,
}, testInfo) => {
  await olderSaveIsKept(page, testInfo, {
    settings: SAVED_BY_V0_5_0,
    bests: BESTS_BY_V0_4_0,
    added: VERSION_9,
    side: "right",
    name: "v0-5-0",
  });
});

/** Pauses the round and opens Settings on General, by key or by touch; returns its buttons. */
async function pauseAndOpenSettings(page, touch) {
  // The touch pause button is in the top-right corner, about 44 px across.
  if (touch) await pressAt(page, { x: (await page.evaluate(() => innerWidth)) - 38, y: 38 }, true);
  else await key(page, "Escape");
  let buttons;
  await expect.poll(async () => (buttons = await pauseMenuButtons(page)), { message: "the pause menu" }).not.toBeNull();
  expect((await settingsLayout(page)).tabs, "the pause menu is not taken for Settings").toBeNull();
  if (touch) await pressAt(page, buttons.settings, true);
  else {
    // Resume, Restart, Settings.
    await key(page, "Tab");
    await key(page, "Tab");
    await key(page, "Enter");
  }
  return settingsOnTab(page, GENERAL);
}

test("a batter changed mid-round waits for the next round, and Settings says so", async ({ page }, testInfo) => {
  // A look at every swing makes this the slowest round: up to 155 seconds on an emulated tablet.
  test.setTimeout(360_000);
  const touch = testInfo.project.metadata.touch;
  // The camera turns after a hit to left field, which puts a right-hander on the right of the
  // screen. With reduced motion it does not chase the ball, so the side is always the batter's own.
  await page.emulateMedia({ reducedMotion: "reduce" });
  const problems = await openGame(page);
  await startRound(page, touch);
  await expectBatterOn(page, "left", "a right-handed batter");

  const settings = await pauseAndOpenSettings(page, touch);
  const batter = settings.controls[0];
  const reads = { before: await inkIn(page, batter.value) };
  if (touch) await pressAt(page, batter.next, true);
  else {
    for (let i = 0; i < 4; i++) await key(page, "Tab");
    await key(page, "ArrowRight");
  }
  await expect.poll(async () => (await savedSettings(page))?.batter_hand, { message: "saved at once" }).toBe("left");
  await waitForSettledCanvas(page);
  await shot(page, testInfo, "next-round-settings");
  const changed = await settingsOnTab(page, GENERAL);
  reads.changed = await inkIn(page, changed.controls[0].value);
  reads.pitcher = await inkIn(page, changed.controls[1].value);
  console.log(`Batter's value draws ${reads.before} pixels, then ${reads.changed}; Pitcher's ${reads.pitcher}`);
  expect(reads.changed, '"Left, next round" is longer than "Right"').toBeGreaterThan(1.8 * reads.before);
  expect(reads.pitcher, "the pitcher, not changed, reads as before").toBeLessThan(1.3 * reads.before);

  // Back, then on with the round.
  if (touch) await pressAt(page, changed.back, true);
  else await key(page, "Escape");
  let menu;
  await expect.poll(async () => (menu = await pauseMenuButtons(page)), { message: "the pause menu" }).not.toBeNull();
  if (touch) await pressAt(page, menu.resume, true);
  else await key(page, "Escape");

  // The batter stays to the last pitch. The round's end writes the best score.
  const { width, height } = await page.evaluate(() => ({ width: innerWidth, height: innerHeight }));
  const sides = [];
  const deadline = Date.now() + 240_000;
  let ended = false;
  while (Date.now() < deadline && !ended) {
    const side = await batterSide(page);
    if (side) sides.push(side);
    if (touch) await page.touchscreen.tap(width * 0.75, height * 0.6);
    else await page.keyboard.press("Space");
    await page.waitForTimeout(300);
    ended = await page.evaluate(() => localStorage.getItem("derby.record.park") !== null);
  }
  expect(ended, "the round ends").toBe(true);
  expect(sides.length, "looks at the batter").toBeGreaterThan(10);
  expect(sides.filter((side) => side !== "left"), "the round keeps its batter").toEqual([]);

  // Play again: the new batter, and nothing left waiting.
  await waitForSettledCanvas(page);
  await startRound(page, touch);
  await expectBatterOn(page, "right", "the next round's left-handed batter");
  await shot(page, testInfo, "next-round-batter");
  const after = await pauseAndOpenSettings(page, touch);
  await shot(page, testInfo, "next-round-settings-after");
  expect(await inkIn(page, after.controls[0].value), '"Left" alone').toBeLessThan(1.3 * reads.before);
  expect(problems).toEqual([]);
});

// --- Spec 012 User Story 1: the bat (T006) ------------------------------------------------------

/** Opens Settings from the title by keyboard and sets Bat to `bat`, one step away, saved at once. */
async function batByKeyboard(page, bat) {
  await key(page, "Tab");
  await key(page, "Enter");
  await settingsOnTab(page, GENERAL);
  await key(page, "Tab");
  await key(page, "Enter");
  await settingsOnTab(page, CUSTOMIZATION);
  // Video, Audio, then Bat.
  for (let i = 0; i < 3; i++) await key(page, "Tab");
  await key(page, "ArrowRight");
  await expect.poll(async () => (await savedSettings(page))?.bat, { message: "the bat saved" }).toBe(bat);
}

/** Every part of this bat is unlike the default one's, so all of it is seen for the first time. */
const RED_TWO_PIECE = { bat: "aluminum", aluminum_color: "red", aluminum_shape: "two_piece" };

/** Waits until the save has every one of `fields`. */
async function expectSaved(page, fields) {
  await expect.poll(() => savedSettings(page), { message: `saved: ${JSON.stringify(fields)}` }).toMatchObject(fields);
}

/** From the title to a red two-piece aluminum bat, by keyboard; Settings stays up, on Bat shape. */
async function redTwoPieceByKeyboard(page) {
  await batByKeyboard(page, "aluminum");
  await key(page, "Tab");
  // Silver, and back round to Red.
  await key(page, "ArrowLeft");
  await key(page, "Tab");
  await key(page, "ArrowRight");
  await expectSaved(page, RED_TWO_PIECE);
}

/** By mouse or touch: Settings from the title, the Customization tab, then its buttons. */
async function customizationByPointer(page, touch) {
  await pressAt(page, await titleSettingsButton(page), touch);
  const { tabs } = await settingsOnTab(page, GENERAL);
  await pressAt(page, tabs[CUSTOMIZATION], touch);
  return settingsOnTab(page, CUSTOMIZATION);
}

test("the bat picked by key, click or tap is kept after a reload", async ({ page }, testInfo) => {
  test.setTimeout(240_000);
  const touch = testInfo.project.metadata.touch;
  const problems = await openGame(page);
  const aluminum = { bat: "aluminum" };
  if (!touch) {
    await batByKeyboard(page, "aluminum");
    await reloadGame(page);
    await expectSettingsKept(page, await savedSettings(page), aluminum);
  }
  const { controls } = await customizationByPointer(page, touch);
  await shot(page, testInfo, touch ? "bat-wood-picture" : "bat-aluminum-picture");
  // Touch starts with wood; the mouse starts with the aluminum picked by keyboard and goes round.
  const presses = touch
    ? [["next", "aluminum"], ["previous", "wood"], ["previous", "aluminum"]]
    : [["previous", "wood"], ["next", "aluminum"], ["next", "wood"], ["next", "aluminum"]];
  for (const [arrow, bat] of presses) {
    await pressAt(page, controls[0][arrow], touch);
    await expect.poll(async () => (await savedSettings(page))?.bat, { message: `${arrow}: saved` }).toBe(bat);
  }
  await waitForSettledCanvas(page);
  await shot(page, testInfo, "bat-picked");

  await reloadGame(page);
  await expectSettingsKept(page, await savedSettings(page), aluminum);
  await startRound(page, touch);
  await expectBatterOn(page, "left", "the round starts");
  await shot(page, testInfo, "bat-aluminum-round");
  expect(problems).toEqual([]);
});

// Spec 012 T023 (SC-005): the longest way, from the title and back to it, in under 20 seconds.
test("a red two-piece aluminum bat is picked by key, click or tap in under 20 seconds, and kept", async ({
  page,
}, testInfo) => {
  test.setTimeout(240_000);
  const touch = testInfo.project.metadata.touch;
  const problems = await openGame(page);
  const seconds = async (pick) => {
    const start = Date.now();
    await pick();
    await expect.poll(async () => (await settingsLayout(page)).tabs, { message: "Back leaves Settings" }).toBeNull();
    const taken = (Date.now() - start) / 1000;
    console.log(`a red two-piece bat in ${taken.toFixed(1)} s`);
    expect(taken).toBeLessThan(20);
  };
  if (!touch) {
    await seconds(async () => {
      await redTwoPieceByKeyboard(page);
      // Bat shape, Team color, Skin tone, then Back.
      for (let i = 0; i < 3; i++) await key(page, "Tab");
      await key(page, "Enter");
    });
    await reloadGame(page);
    await expectSettingsKept(page, await savedSettings(page), RED_TWO_PIECE);
    // Back to the default bat for the mouse.
    await page.evaluate(() => localStorage.clear());
    await reloadGame(page);
  }
  await seconds(async () => {
    const wood = await customizationByPointer(page, touch);
    expect(wood.controls.length, "no Bat shape for wood").toBe(tabControls(touch)[CUSTOMIZATION].length);
    await pressAt(page, wood.controls[0].next, touch);
    await expectSaved(page, { bat: "aluminum" });
    let layout;
    await expect
      .poll(async () => (layout = await settingsLayout(page)).controls?.length, { message: "Bat shape shows" })
      .toBe(tabControls(touch, "aluminum")[CUSTOMIZATION].length);
    await pressAt(page, layout.controls[1].previous, touch);
    await expectSaved(page, { aluminum_color: "red" });
    await pressAt(page, layout.controls[2].next, touch);
    await expectSaved(page, RED_TWO_PIECE);
    await pressAt(page, layout.back, touch);
  });
  await reloadGame(page);
  await expectSettingsKept(page, await savedSettings(page), RED_TWO_PIECE);

  // With wood the row's place is empty: a press there does nothing, and the shape is still kept.
  const aluminum = await customizationByPointer(page, touch);
  await shot(page, testInfo, "bat-red-two-piece-picture");
  await pressAt(page, aluminum.controls[0].next, touch);
  await expectSaved(page, { ...RED_TWO_PIECE, bat: "wood" });
  await expect
    .poll(async () => (await settingsLayout(page)).controls?.length, { message: "Bat shape goes" })
    .toBe(tabControls(touch)[CUSTOMIZATION].length);
  await shot(page, testInfo, "bat-wood-empty-place");
  await pressAt(page, aluminum.controls[2].next, touch);
  await page.waitForTimeout(500);
  await expectSaved(page, { ...RED_TWO_PIECE, bat: "wood" });
  await pressAt(page, aluminum.controls[0].next, touch);
  await expectSaved(page, RED_TWO_PIECE);
  await pressAt(page, aluminum.back, touch);
  await expect.poll(async () => (await settingsLayout(page)).tabs, { message: "Back leaves Settings" }).toBeNull();
  await startRound(page, touch);
  await expectBatterOn(page, "left", "the round starts");
  await shot(page, testInfo, "bat-red-two-piece-round");
  expect(problems).toEqual([]);
});

test("the pictures of the bat and the batter are never taken for buttons", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  test.setTimeout(240_000);
  const problems = await openGame(page);
  const bats = [
    ...["natural", "brown", "cherry", "mahogany", "walnut", "black"].map((wood_color) => ({ bat: "wood", wood_color })),
    { bat: "aluminum", aluminum_color: "silver" },
    { bat: "aluminum", aluminum_color: "black" },
    { bat: "aluminum", aluminum_color: "blue" },
    { bat: "aluminum", aluminum_color: "red" },
    ...["silver", "black", "blue", "red"].map((aluminum_color) => ({
      bat: "aluminum",
      aluminum_color,
      aluminum_shape: "two_piece",
    })),
  ];
  // Every team color, skin tone and hand too, in turn.
  const teams = ["blue", "red", "green", "purple", "orange", "black"];
  const skins = ["fair", "light", "tan", "brown", "dark"];
  for (const [index, bat] of bats.entries()) {
    const picks = { team_color: teams[index % teams.length], skin_tone: skins[index % skins.length] };
    const name = Object.values({ ...bat, ...picks }).join("-");
    const batter_hand = index % 2 ? "left" : "right";
    const saved = { ...SAVED_BY_V0_5_0, ...VERSION_9, ui_size: "medium", batter_hand, ...picks, ...bat };
    await page.evaluate((saved) => localStorage.setItem("derby.settings", JSON.stringify(saved)), saved);
    await reloadGame(page);
    const layout = await customizationByPointer(page, false);
    await shot(page, testInfo, `picture-${name}`);
    expect(layout.controls.map((control) => control.kind), name).toEqual(tabControls(false, bat.bat)[CUSTOMIZATION]);
    expect(layout.back, name).not.toBeNull();
    expect(layout.restore, name).not.toBeNull();
  }
  expect(problems).toEqual([]);
});

// FR-016, SC-007: nothing about the bat is seen for the first time mid-pitch.
test("after picking a red two-piece aluminum bat, the first pitch and hit are as smooth as the second", async ({ page }, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  await watchLoading(page);
  const problems = await openGame(page);
  await redTwoPieceByKeyboard(page);
  await key(page, "Escape");
  await expect.poll(async () => (await settingsLayout(page)).tabs, { message: "Escape leaves Settings" }).toBeNull();
  // Focus is back on the title's Settings button; Start is the stop before it.
  await key(page, "Shift+Tab");
  const { pitches, swings, missed } = await firstTwoPitches(page);
  console.log(
    `a red two-piece bat's longest frame: pitches ${pitches.map(Math.round)}, swings ${swings.map(Math.round)}; MISS pixels ${missed}`,
  );
  expect(missed[0], "the first swing hits the ball").toBeLessThan(MISS_PIXELS);
  expect(pitches[0]).toBeLessThanOrEqual(pitches[1] + 50);
  expect(swings[0]).toBeLessThanOrEqual(swings[1] + 50);
  expect(problems).toEqual([]);
});

// --- Spec 013 User Story 3: the team color and the skin tone (T021) ------------------------------

/** What v0.6.0 saved (version 9), with nothing about the bat at its default. */
const SAVED_BY_V0_6_0 = {
  ...SAVED_BY_V0_5_0,
  schema_version: 9,
  bat: "aluminum",
  wood_color: "walnut",
  aluminum_color: "red",
  aluminum_shape: "two_piece",
};

// FR-022: the picks are new, and nothing else changes.
test("a v0.6.0 save opens with the blue team and the light skin, with every setting and best score kept", async ({
  page,
}, testInfo) => {
  await olderSaveIsKept(page, testInfo, {
    settings: SAVED_BY_V0_6_0,
    bests: BESTS_BY_V0_4_0,
    added: VERSION_10,
    side: "right",
    name: "v0-6-0",
  });
});

const PURPLE_AND_TAN = { team_color: "purple", skin_tone: "tan" };

/** From the title to Settings' Team color, by keyboard, with the wood bat. */
async function teamColorByKeyboard(page) {
  await key(page, "Tab");
  await key(page, "Enter");
  await settingsOnTab(page, GENERAL);
  await key(page, "Tab");
  await key(page, "Enter");
  await settingsOnTab(page, CUSTOMIZATION);
  // Video, Audio, Bat, Bat color, then Team color.
  for (let i = 0; i < 5; i++) await key(page, "Tab");
}

/** From the title to a purple team and the tan skin, by keyboard; Settings stays up, on Skin tone. */
async function purpleAndTanByKeyboard(page) {
  await teamColorByKeyboard(page);
  for (let i = 0; i < 3; i++) await key(page, "ArrowRight");
  await key(page, "Tab");
  await key(page, "ArrowRight");
  await expectSaved(page, PURPLE_AND_TAN);
}

// SC-008: from the title and back to it, in under 20 seconds.
test("another team color and skin tone are picked by key, click or tap in under 20 seconds, and kept", async ({
  page,
}, testInfo) => {
  test.setTimeout(240_000);
  const touch = testInfo.project.metadata.touch;
  const problems = await openGame(page);
  const seconds = async (pick) => {
    const start = Date.now();
    await pick();
    await expect.poll(async () => (await settingsLayout(page)).tabs, { message: "Back leaves Settings" }).toBeNull();
    const taken = (Date.now() - start) / 1000;
    console.log(`a purple team and the tan skin in ${taken.toFixed(1)} s`);
    expect(taken).toBeLessThan(20);
  };
  if (!touch) {
    await seconds(async () => {
      await purpleAndTanByKeyboard(page);
      await key(page, "Tab");
      await key(page, "Enter");
    });
    await reloadGame(page);
    await expectSettingsKept(page, await savedSettings(page), PURPLE_AND_TAN);
    // Back to the defaults for the mouse.
    await page.evaluate(() => localStorage.clear());
    await reloadGame(page);
  }
  await seconds(async () => {
    const { controls, back } = await customizationByPointer(page, touch);
    // Bat and Bat color are the first two.
    for (const team_color of ["red", "green", "purple"]) {
      await pressAt(page, controls[2].next, touch);
      await expectSaved(page, { team_color });
    }
    await pressAt(page, controls[3].next, touch);
    await expectSaved(page, PURPLE_AND_TAN);
    await pressAt(page, back, touch);
  });
  await reloadGame(page);
  await expectSettingsKept(page, await savedSettings(page), PURPLE_AND_TAN);
  const { back } = await customizationByPointer(page, touch);
  await shot(page, testInfo, "purple-and-tan-picture");
  await pressAt(page, back, touch);
  await expect.poll(async () => (await settingsLayout(page)).tabs, { message: "Back leaves Settings" }).toBeNull();
  await startRound(page, touch);
  await expectBatterOn(page, "left", "the batter in purple", "purple");
  await shot(page, testInfo, "purple-and-tan-round");
  expect(problems).toEqual([]);
});

// FR-024, SC-010: no color is seen for the first time with a pause.
test("the first change of each pick, and the first pitch and swing after it, are as smooth as the second", async ({
  page,
}, testInfo) => {
  test.skip(testInfo.project.name !== "desktop", "one browser is enough");
  await watchLoading(page);
  const problems = await openGame(page);
  await teamColorByKeyboard(page);
  const teams = [await longestAfter(page, "ArrowRight"), await longestAfter(page, "ArrowRight")];
  await key(page, "Tab");
  const skins = [await longestAfter(page, "ArrowRight"), await longestAfter(page, "ArrowRight")];
  await expectSaved(page, { team_color: "green", skin_tone: "brown" });
  await key(page, "Escape");
  await expect.poll(async () => (await settingsLayout(page)).tabs, { message: "Escape leaves Settings" }).toBeNull();
  // Focus is back on the title's Settings button; Start is the stop before it.
  await key(page, "Shift+Tab");
  const { pitches, swings, missed } = await firstTwoPitches(page);
  console.log(
    `picks' longest frame: team colors ${teams.map(Math.round)}, skin tones ${skins.map(Math.round)}, ` +
      `pitches ${pitches.map(Math.round)}, swings ${swings.map(Math.round)}; MISS pixels ${missed}`,
  );
  expect(missed[0], "the first swing hits the ball").toBeLessThan(MISS_PIXELS);
  for (const [first, second] of [teams, skins, pitches, swings]) expect(first).toBeLessThanOrEqual(second + 50);
  expect(problems).toEqual([]);
});
