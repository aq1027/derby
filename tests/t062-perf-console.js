// Spec 002 T062: frame rate, swing feedback latency, and theme / interface-size switch time.
//
// Paste this whole file into the DevTools console on the running game (release build), then:
//   1. In each theme you want measured (at least Retro Arcade, the heaviest), play all ten pitches,
//      swinging with Space or a click. Every Space press and left click counts as an input; menu
//      clicks measure the same input-to-frame path as swings, so they are counted too.
//   2. Open Settings and switch the theme and the interface size several times each, by keyboard
//      and by mouse.
//   3. Run `copy(derbyPerf.report())` to copy a Markdown summary for tests/browser-smoke.md, or
//      `derbyPerf.report()` to print it. `derbyPerf.stop()` ends the recording.
//
// How each number is taken (the same render-opportunity proxy as spec 001 T061/T063):
// - Frames: every requestAnimationFrame interval, tagged with the theme active at the time.
//   Intervals over 1 s (hidden tab, breakpoints) are dropped.
// - Swing latency: from the Space keydown or left mouse-button press to the next animation frame
//   (when the game reads the input) and to the frame after that (when the swing frame has been
//   drawn; the conservative figure to compare against 100 ms).
// - Switch latency: the game saves settings in the same frame it restyles, so a `derby.settings`
//   write whose theme or ui_size changed marks the frame the change was applied. The script times
//   from the last key press or mouse press before it (game buttons fire on press) to that write,
//   and to the next animation
//   frame after it, when the restyled frame has been drawn. It also notes the longest frame in the
//   second after the switch, to show the switch caused no hitch.
// Whether any partially restyled frame is visible (SC-010) still needs a look by eye.
// A frame rate stuck near 30 or 32 FPS in every theme is usually a cap outside the game (Remote
// Desktop, Chrome's Energy Saver, or a laptop on battery): run `derbyPerf.blankCheck()` in a new
// blank tab after pasting this file there, and compare.
(() => {
  if (window.derbyPerf) window.derbyPerf.stop();

  const KEY = "derby.settings";
  const BUDGET_MS = 100;
  const MAX_INTERVAL_MS = 1000;
  const HITCH_WINDOW_MS = 1000;
  // A 60 Hz frame is 16.67 ms, and requestAnimationFrame timestamps jitter by about 0.1 ms, so a
  // steady 60 Hz display reports intervals of 16.6 and 16.8 ms in equal measure. Allow 0.8 ms of
  // jitter: a dropped frame at 60 Hz is about 33 ms, so nothing real falls between.
  const SMOOTH_MS = 17.5;

  const readSettings = (raw) => {
    try {
      const value = JSON.parse(raw ?? "{}");
      return { theme: value.theme ?? "ballpark", ui_size: value.ui_size ?? "medium" };
    } catch {
      return { theme: "unknown", ui_size: "unknown" };
    }
  };

  const state = {
    running: true,
    settings: readSettings(localStorage.getItem(KEY)),
    frames: [], // { theme, ms, at }
    lastFrame: null,
    lastInput: null, // { at, kind }
    swings: [], // { theme, next, drawn }
    switches: [], // { what, from, to, by, applied, visible, longestAfter }
  };

  const onFrame = (now) => {
    if (!state.running) return;
    if (state.lastFrame !== null) {
      const ms = now - state.lastFrame;
      if (ms <= MAX_INTERVAL_MS) state.frames.push({ theme: state.settings.theme, ms, at: now });
    }
    state.lastFrame = now;
    requestAnimationFrame(onFrame);
  };
  requestAnimationFrame(onFrame);

  const timeInput = (pressed, by) => {
    const theme = state.settings.theme;
    requestAnimationFrame((next) => {
      requestAnimationFrame((drawn) => {
        state.swings.push({ theme, by, next: next - pressed, drawn: drawn - pressed });
      });
    });
  };
  const onKeyDown = (event) => {
    if (!state.running || event.repeat) return;
    state.lastInput = { at: event.timeStamp, kind: `key ${event.code}` };
    if (event.code === "Space") timeInput(event.timeStamp, "Space");
  };
  const onPointerDown = (event) => {
    if (!state.running || event.button !== 0) return;
    state.lastInput = { at: event.timeStamp, kind: "mouse" };
    timeInput(event.timeStamp, "click");
  };
  window.addEventListener("keydown", onKeyDown, true);
  window.addEventListener("pointerdown", onPointerDown, true);

  const originalSetItem = Storage.prototype.setItem;
  Storage.prototype.setItem = function (key, value) {
    const result = originalSetItem.apply(this, arguments);
    if (state.running && this === localStorage && key === KEY) {
      const applied = performance.now();
      const before = state.settings;
      const after = readSettings(value);
      state.settings = after;
      const input = state.lastInput;
      for (const what of ["theme", "ui_size"]) {
        if (before[what] === after[what] || !input) continue;
        const record = {
          what,
          from: before[what],
          to: after[what],
          by: input.kind,
          applied: applied - input.at,
          visible: null,
          longestAfter: null,
        };
        state.switches.push(record);
        requestAnimationFrame((drawn) => {
          record.visible = drawn - input.at;
        });
        setTimeout(() => {
          const after = state.frames.filter((f) => f.at > applied && f.at <= applied + HITCH_WINDOW_MS);
          record.longestAfter = Math.max(0, ...after.map((f) => f.ms));
        }, HITCH_WINDOW_MS + 50);
      }
    }
    return result;
  };

  const quantile = (values, q) => {
    if (!values.length) return NaN;
    const sorted = [...values].sort((a, b) => a - b);
    return sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))];
  };
  const ms = (value) => (Number.isFinite(value) ? `${value.toFixed(1)} ms` : "n/a");
  const pass = (ok) => (ok ? "Pass" : "**Fail**");

  const frameRow = (label, frames) => {
    const intervals = frames.map((f) => f.ms);
    const total = intervals.reduce((sum, v) => sum + v, 0);
    const fps = total ? (intervals.length * 1000) / total : NaN;
    const smooth = intervals.filter((v) => v <= SMOOTH_MS).length / (intervals.length || 1);
    return `| ${label} | ${(total / 1000).toFixed(1)} s | ${fps.toFixed(2)} | ${ms(quantile(intervals, 0.5))} | ${ms(
      quantile(intervals, 0.95),
    )} | ${(smooth * 100).toFixed(1)}% | ${pass(smooth >= 0.95)} |`;
  };

  const report = () => {
    const lines = [];
    const themes = [...new Set(state.frames.map((f) => f.theme))];
    lines.push(`Recorded ${new Date().toISOString().slice(0, 16).replace("T", " ")} with \`tests/t062-perf-console.js\`.`);
    lines.push(
      `Browser: ${navigator.userAgent}. Viewport ${innerWidth}x${innerHeight}, device pixel ratio ${devicePixelRatio}, screen ${screen.width}x${screen.height}.`,
    );
    lines.push("");
    lines.push(`**Frame rate** (SC-007, spec 001 SC-003: 60 displayed FPS; pass when at least 95% of frames take 16.7 ms or less, with ${(SMOOTH_MS - 16.7).toFixed(1)} ms allowed for timestamp jitter)`);
    lines.push("");
    lines.push(`| Theme | Sampled | FPS | p50 | p95 | Frames <= ${SMOOTH_MS} ms | Result |`);
    lines.push("|-------|---------|-----|-----|-----|-------------------|--------|");
    for (const theme of themes) lines.push(frameRow(theme, state.frames.filter((f) => f.theme === theme)));
    if (themes.length > 1) lines.push(frameRow("all", state.frames));
    lines.push("");
    lines.push("**Swing feedback latency** (SC-007, spec 001 SC-004: within 100 ms; keydown to next frame, and to the frame after it)");
    lines.push("");
    lines.push("| Theme | Inputs (Space / click) | Next frame p50 / max | Drawn p50 / p95 / max | Result |");
    lines.push("|-------|------------------------|----------------------|-----------------------|--------|");
    for (const theme of [...new Set(state.swings.map((s) => s.theme))]) {
      const swings = state.swings.filter((s) => s.theme === theme);
      const next = swings.map((s) => s.next);
      const drawn = swings.map((s) => s.drawn);
      const worst = Math.max(...drawn);
      lines.push(
        `| ${theme} | ${swings.filter((s) => s.by === "Space").length} / ${swings.filter((s) => s.by === "click").length} | ${ms(quantile(next, 0.5))} / ${ms(Math.max(...next))} | ${ms(quantile(drawn, 0.5))} / ${ms(
          quantile(drawn, 0.95),
        )} / ${ms(worst)} | ${pass(worst <= BUDGET_MS)} |`,
      );
    }
    lines.push("");
    lines.push("**Theme and interface-size switches** (SC-010: fully visible within 100 ms of the input)");
    lines.push("");
    lines.push("| # | Setting | From -> to | Input | Input to applied | Input to visible | Longest frame in next 1 s | Result |");
    lines.push("|---|---------|------------|-------|------------------|------------------|---------------------------|--------|");
    state.switches.forEach((s, i) => {
      lines.push(
        `| ${i + 1} | ${s.what === "theme" ? "Theme" : "Interface size"} | ${s.from} -> ${s.to} | ${s.by} | ${ms(s.applied)} | ${ms(
          s.visible,
        )} | ${ms(s.longestAfter ?? NaN)} | ${pass(s.visible !== null && s.visible <= BUDGET_MS)} |`,
      );
    });
    if (!state.switches.length) lines.push("| - | no theme or size change recorded | | | | | | |");
    lines.push("");
    lines.push("Partially restyled frame seen by eye: _record yes/no_.");
    const text = lines.join("\n");
    console.log(text);
    return text;
  };

  const stop = () => {
    state.running = false;
    Storage.prototype.setItem = originalSetItem;
    window.removeEventListener("keydown", onKeyDown, true);
    window.removeEventListener("pointerdown", onPointerDown, true);
    console.log("derbyPerf stopped.");
  };

  // Frame rate with nothing else running, to tell a browser or display cap from the game's cost.
  const blankCheck = (seconds = 10) =>
    new Promise((resolve) => {
      const intervals = [];
      let last = null;
      const end = performance.now() + seconds * 1000;
      const tick = (now) => {
        if (last !== null) intervals.push(now - last);
        last = now;
        if (now < end) return requestAnimationFrame(tick);
        const fps = (intervals.length * 1000) / intervals.reduce((sum, v) => sum + v, 0);
        const text = `Blank-tab check: ${fps.toFixed(2)} FPS, p50 ${ms(quantile(intervals, 0.5))} over ${seconds} s.`;
        console.log(text);
        resolve(text);
      };
      requestAnimationFrame(tick);
    });

  window.derbyPerf = { report, stop, blankCheck, state };
  console.log(
    `derbyPerf recording (theme ${state.settings.theme}, size ${state.settings.ui_size}). ` +
      "Play a round (swing with Space or a click), switch theme and size in Settings, then run copy(derbyPerf.report()).",
  );
})();
