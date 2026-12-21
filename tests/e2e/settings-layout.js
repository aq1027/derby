// Finds the Settings panel's buttons on the canvas (spec 011 User Story 4). The game draws
// everything on one canvas, so its buttons are found by colour in a screenshot: in the default
// Ballpark theme a primary button is gold and a secondary button, stepper arrow or toggle is the
// raised navy. Where they are, one to another, says which is which: the tab line is the row of
// four buttons with one gold (the tab shown), and Back and Restore defaults are the row of two
// with gold on the left. A wide pause menu is a row of four with one gold too, but has no Back row.

/**
 * Runs in the page: the filled gold and raised-navy blocks of a PNG screenshot, as bounding boxes
 * in CSS pixels. Runs of one colour along a row are joined to runs they touch on the row above,
 * so a button's label (another colour) does not split it.
 */
async function blocksInPage(data) {
  const image = new Image();
  image.src = `data:image/png;base64,${data}`;
  await image.decode();
  const canvas = new OffscreenCanvas(image.width, image.height);
  const context = canvas.getContext("2d");
  context.drawImage(image, 0, 0);
  const { data: pixels, width, height } = context.getImageData(0, 0, image.width, image.height);
  const near = (i, [r, g, b], tolerance) =>
    Math.abs(pixels[i] - r) <= tolerance &&
    Math.abs(pixels[i + 1] - g) <= tolerance &&
    Math.abs(pixels[i + 2] - b) <= tolerance;
  // Default, focused and hover colours (Ballpark), so a hovered button is still found.
  const kindAt = (i) => {
    if (near(i, [250, 194, 46], 14) || near(i, [255, 219, 107], 14)) return "gold";
    if (near(i, [26, 41, 74], 6) || near(i, [41, 61, 102], 6)) return "raised";
    return null;
  };
  const minRun = 6;
  const parent = [];
  const find = (a) => {
    while (parent[a] !== a) {
      parent[a] = parent[parent[a]];
      a = parent[a];
    }
    return a;
  };
  const runs = [];
  let previousRow = [];
  for (let y = 0; y < height; y++) {
    const row = [];
    let start = -1;
    let kind = null;
    for (let x = 0; x <= width; x++) {
      const here = x < width ? kindAt((y * width + x) * 4) : null;
      if (here !== kind) {
        if (kind && x - start >= minRun) {
          const run = { id: runs.length, y, start, end: x, kind };
          parent.push(run.id);
          runs.push(run);
          for (const above of previousRow) {
            if (above.kind === kind && above.start < run.end && run.start < above.end) {
              parent[find(run.id)] = find(above.id);
            }
          }
          row.push(run);
        }
        start = x;
        kind = here;
      }
    }
    previousRow = row;
  }
  const blocks = new Map();
  for (const run of runs) {
    const root = find(run.id);
    const block = blocks.get(root) ?? { kind: run.kind, x0: run.start, x1: run.end, y0: run.y, y1: run.y + 1, pixels: 0 };
    block.x0 = Math.min(block.x0, run.start);
    block.x1 = Math.max(block.x1, run.end);
    block.y0 = Math.min(block.y0, run.y);
    block.y1 = Math.max(block.y1, run.y + 1);
    block.pixels += run.end - run.start;
    blocks.set(root, block);
  }
  return [...blocks.values()];
}

const center = (block) => ({ x: (block.x0 + block.x1) / 2, y: (block.y0 + block.y1) / 2 });
const tall = (block) => block.y1 - block.y0;
const wide = (block) => block.x1 - block.x0;
const between = (left, right) => ({ x0: left.x1, x1: right.x0, y0: left.y0, y1: left.y1 });

/** Blocks whose middles share a line, top to bottom, each sorted left to right. */
function rowsOf(blocks) {
  const rows = [];
  for (const block of [...blocks].sort((a, b) => center(a).y - center(b).y)) {
    const row = rows.find((each) => Math.abs(center(each[0]).y - center(block).y) < tall(each[0]) / 2);
    if (row) row.push(block);
    else rows.push([block]);
  }
  return rows.map((row) => row.sort((a, b) => a.x0 - b.x0));
}

/**
 * The Settings panel's buttons as the screen shows them, or `{ tabs: null }` when the tab line or
 * the Back row is not on the screen: `tabs` (General, Customization, Video, Audio) with `shown`, the index of the gold one; `back`
 * and `restore`; and `controls`, the shown rows' steppers (`previous`, `next`, and `value`, the box
 * between them) and toggles (`at`) in reading order (down the left column, then the right one on a compact screen).
 */
async function settingsLayout(page) {
  const png = (await page.screenshot({ timeout: 15_000, scale: "css" })).toString("base64");
  const viewport = await page.evaluate(() => ({ width: innerWidth, height: innerHeight }));
  const found = (await page.evaluate(blocksInPage, png)).filter(
    (block) => tall(block) >= 14 && wide(block) >= 14 && block.pixels >= 0.4 * tall(block) * wide(block),
  );
  const rows = rowsOf(found);
  const tabRow = rows.find(
    (row) => row.length === 4 && row.filter((block) => block.kind === "gold").length === 1,
  );
  const actionRow = rows.find(
    (row) => row !== tabRow && row.length === 2 && row[0].kind === "gold" && row[1].kind === "raised",
  );
  if (!tabRow || !actionRow) return { tabs: null, viewport };
  const buttonHeight = tall(tabRow[0]);
  const like = (block) => tall(block) > 0.7 * buttonHeight && tall(block) < 1.4 * buttonHeight;
  // Compact (under 540 high): two label | control columns across the panel.
  const compact = viewport.height < 540;
  const below = rows
    .filter((row) => row !== actionRow && center(row[0]).y > center(tabRow[0]).y)
    .map((row) => row.filter((block) => block.kind === "raised" && like(block)))
    .filter((row) => row.length > 0);
  // In each row, two square buttons side by side are a stepper's arrows; a wide one is a toggle.
  // A control's column (on a compact screen) is where it starts: a stepper's value can stretch its
  // right arrow past the middle of the screen.
  const square = (block) => wide(block) < 1.6 * tall(block);
  const cells = [];
  for (const row of below) {
    for (let i = 0; i < row.length; i++) {
      const block = row[i];
      const control =
        square(block) && row[i + 1] && square(row[i + 1])
          ? { kind: "stepper", value: between(block, row[i + 1]), previous: center(block), next: center(row[++i]) }
          : { kind: "toggle", at: center(block) };
      const column = compact && center(block).x >= viewport.width / 2 ? 1 : 0;
      cells.push({ column, y: center(block).y, control });
    }
  }
  cells.sort((a, b) => a.column - b.column || a.y - b.y);
  const controls = cells.map((cell) => cell.control);
  return {
    viewport,
    compact,
    tabs: tabRow.map(center),
    shown: tabRow.findIndex((block) => block.kind === "gold"),
    back: center(actionRow[0]),
    restore: center(actionRow[1]),
    controls,
  };
}

/**
 * How much is written in `box`: its pixels that are not its commonest color. The game's words cannot
 * be read from the canvas, but "Left, next round" draws far more than "Left".
 */
async function inkIn(page, box) {
  const png = (await page.screenshot({ timeout: 15_000, scale: "css" })).toString("base64");
  return page.evaluate(
    async ({ data, box }) => {
      const image = new Image();
      image.src = `data:image/png;base64,${data}`;
      await image.decode();
      const canvas = new OffscreenCanvas(image.width, image.height);
      const context = canvas.getContext("2d");
      context.drawImage(image, 0, 0);
      // Clear of the arrows' borders at either end.
      const { data: pixels } = context.getImageData(box.x0 + 4, box.y0, box.x1 - box.x0 - 8, box.y1 - box.y0);
      const colors = new Map();
      for (let i = 0; i < pixels.length; i += 4) {
        const color = (pixels[i] << 16) | (pixels[i + 1] << 8) | pixels[i + 2];
        colors.set(color, (colors.get(color) ?? 0) + 1);
      }
      return pixels.length / 4 - Math.max(...colors.values());
    },
    { data: png, box },
  );
}

/**
 * The pause menu's buttons in reading order, Resume (gold), Restart, Settings and Title, or null
 * while it is not on the screen.
 */
async function pauseMenuButtons(page) {
  const png = (await page.screenshot({ timeout: 15_000, scale: "css" })).toString("base64");
  const found = (await page.evaluate(blocksInPage, png)).filter((block) => tall(block) >= 14 && wide(block) >= 14);
  const gold = found.filter((block) => block.kind === "gold");
  if (gold.length !== 1) return null;
  // The menu's own panel is raised navy too, and much taller.
  const buttons = found.filter((block) => tall(block) < 1.5 * tall(gold[0]));
  if (buttons.length !== 4) return null;
  const [resume, restart, settings, title] = rowsOf(buttons).flat().map(center);
  return { resume, restart, settings, title };
}

/**
 * The title's Settings button: the raised button nearest the gold Start button that is as wide
 * as a button (the mode picker's arrows are narrower).
 */
async function titleSettingsButton(page) {
  const png = (await page.screenshot({ timeout: 15_000, scale: "css" })).toString("base64");
  const found = (await page.evaluate(blocksInPage, png)).filter((block) => tall(block) >= 14 && wide(block) >= 14);
  const start = found
    .filter((block) => block.kind === "gold")
    .sort((a, b) => b.pixels - a.pixels)[0];
  if (!start) return null;
  const candidates = found.filter(
    (block) => block.kind === "raised" && wide(block) > 0.6 * wide(start) && tall(block) < 1.5 * tall(start),
  );
  const distance = (block) => Math.hypot(center(block).x - center(start).x, center(block).y - center(start).y);
  const nearest = candidates.sort((a, b) => distance(a) - distance(b))[0];
  return nearest ? center(nearest) : null;
}

module.exports = { blocksInPage, inkIn, pauseMenuButtons, settingsLayout, titleSettingsButton };
