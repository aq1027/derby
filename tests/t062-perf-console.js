// Spec 002 T062: frame rate, swing feedback latency, and theme / interface-size switch time.
// Spec 005 T034: also the camera view (plate or side) and camera switch time.
// Spec 006 T045: also touch swings, for phones and tablets.
// Spec 010 T011: also every pause over 100 ms while the page is in view, with what happened around it.
//
// Paste this whole file into the DevTools console on the running game (release build), then:
//   1. In each theme you want measured (at least Retro Arcade, the heaviest), play all ten pitches,
//      swinging with Space, a click, or a tap. Every Space press and left click counts as an input;
//      menu clicks measure the same input-to-frame path as swings, so they are counted too. A touch
//      counts as a swing input only when it starts in the swing half (the right half by default, the
//      left half with Touch zones set to "Right loads"); a touch in the load half does not. Taps on
//      the pause control and on menu buttons in the swing half are counted too, as clicks are.
//   2. Open Settings and switch the theme and the interface size several times each, by keyboard
//      and by mouse. For spec 005, play a round in each camera view and switch the camera several
//      times with C and with the Settings row.
//   3. Run `copy(derbyPerf.report())` to copy a Markdown summary for tests/browser-smoke.md, or
//      `derbyPerf.report()` to print it. `derbyPerf.stop()` ends the recording.
//
// How each number is taken (the same render-opportunity proxy as spec 001 T061/T063):
// - Frames: every requestAnimationFrame interval, tagged with the theme and camera view active at
//   the time.
//   Intervals over 1 s are left out of the table, which says how many. They are still in the pauses.
// - Pauses: every requestAnimationFrame interval over 100 ms, however long, unless the page was hidden
//   during it. Each is listed with what happened from half a second before it to its end: keys, taps and
//   clicks, sound sent for the first time or slowly, and the first draw with each graphics program and drawing state since the
//   recording began, with how long the call took if it was 2 ms or more. Browsers finish preparing a
//   program on its first draw, and some prepare it again for another state, such as see-through.
//   A draw is only queued by the call, so the pause it causes can follow it. "Code stuck" is the
//   longest the page's own code could not run: near the pause's length, the page was busy or waiting;
//   much shorter, only its drawing was late.
// - Swing latency: from the Space keydown or left mouse-button press to the next animation frame
//   (when the game reads the input) and to the frame after that (when the swing frame has been
//   drawn; the conservative figure to compare against 100 ms).
// - Switch latency: the game saves settings in the same frame it restyles, so a `derby.settings`
//   write whose theme, ui_size, or camera_view changed marks the frame the change was applied. The script times
//   from the last key press or mouse press before it (game buttons fire on press) to that write,
//   and to the next animation
//   frame after it, when the restyled frame has been drawn. It also notes the longest frame in the
//   second after the switch, to show the switch caused no hitch.
// - Touch: a touch pointerdown in the swing half is timed like a click and labelled "touch". The half
//   comes from `touch_zones` in `derby.settings`, split at the middle of the window as the game does
//   (spec 006 contracts/touch-input.md). Every touch, in either half, counts as the last input for
//   switch timing, since menu buttons fire on a tap anywhere.
// Whether any partially restyled frame is visible (SC-010) still needs a look by eye.
//
// On a phone, where there is no console to paste into, run it from a bookmark. Build the bookmark's
// address from the repository root with Node (tests/perf-bookmark.js has the details):
//   node tests/perf-bookmark.js > perf-bookmark.txt
// Make a bookmark of any page, edit it, and replace its URL with the contents of perf-bookmark.txt.
// Open the game, then pick the bookmark to start recording. Pick it again to see the report, with a
// Copy button; `derbyPerf.show()` does the same from a console.
// On Android, `chrome://inspect` gives the phone tab a console, so pasting this file works there too.
// A frame rate stuck near 30 or 32 FPS in every theme is usually a cap outside the game (Remote
// Desktop, Chrome's Energy Saver, or a laptop on battery): run `derbyPerf.blankCheck()` in a new
// blank tab after pasting this file there, and compare.
(() => {
  if (window.derbyPerf) window.derbyPerf.stop();

  // Printed in the banner and the report, so an old copy pasted from elsewhere is easy to spot.
  const SCRIPT_VERSION = "spec 010";
  const KEY = "derby.settings";
  const BUDGET_MS = 100;
  const MAX_INTERVAL_MS = 1000;
  const PAUSE_MS = 100;
  // How long before a pause its events are listed, and the shortest call worth timing.
  const PAUSE_LEAD_MS = 500;
  const SLOW_CALL_MS = 2;
  const HITCH_WINDOW_MS = 1000;
  // A 60 Hz frame is 16.67 ms, and requestAnimationFrame timestamps jitter by about 0.1 ms, so a
  // steady 60 Hz display reports intervals of 16.6 and 16.8 ms in equal measure. Allow 0.8 ms of
  // jitter: a dropped frame at 60 Hz is about 33 ms, so nothing real falls between.
  const SMOOTH_MS = 17.5;
  // A frame longer than this at 60 Hz means at least one frame was dropped.
  const DROPPED_MS = 25;
  const startedAt = performance.now();

  const readSettings = (raw) => {
    try {
      const value = JSON.parse(raw ?? "{}");
      return {
        theme: value.theme ?? "ballpark",
        ui_size: value.ui_size ?? "medium",
        // Versions 1 and 2 have no camera_view and load as the plate view (spec 005 FR-013).
        camera_view: value.camera_view ?? "plate",
        // Versions before 4 have no touch_zones and load as "left_loads" (spec 006).
        touch_zones: value.touch_zones ?? "left_loads",
      };
    } catch {
      return { theme: "unknown", ui_size: "unknown", camera_view: "unknown", touch_zones: "left_loads" };
    }
  };

  // Frames and swings are grouped by theme and camera view.
  const group = (settings) => `${settings.theme} / ${settings.camera_view}`;
  const SETTING_NAMES = { theme: "Theme", ui_size: "Interface size", camera_view: "Camera" };

  const state = {
    running: true,
    settings: readSettings(localStorage.getItem(KEY)),
    frames: [], // { group, ms, at }
    lastFrame: null,
    lastInput: null, // { at, kind }
    swings: [], // { group, by, at, next, drawn, longestAfter }
    switches: [], // { what, from, to, by, applied, visible, longestAfter }
    leftOut: 0, // frames over MAX_INTERVAL_MS, not in the frame rate table
    hiddenAt: document.hidden ? Infinity : -Infinity, // when the page was last hidden; Infinity while it is
    lastBeat: performance.now(), // when the page's code last ran: a 20 ms timer or a frame
    gaps: [], // { from, to }: the last stretches in which it could not
    events: [], // { at, what, ms }: what may explain a pause
    pauses: [], // { at, ms, stuck, swings, events }
  };

  const note = (at, what, ms = 0) => {
    state.events.push({ at, what, ms });
    if (state.events.length > 400) state.events.splice(0, 200);
  };

  const onHide = () => {
    state.hiddenAt = document.hidden ? Infinity : performance.now();
  };
  document.addEventListener("visibilitychange", onHide);

  const beat = () => {
    const now = performance.now();
    if (now - state.lastBeat > 1) state.gaps.push({ from: state.lastBeat, to: now });
    if (state.gaps.length > 200) state.gaps.splice(0, 100);
    state.lastBeat = now;
  };

  const onFrame = (now) => {
    if (!state.running) return;
    beat();
    if (state.lastFrame !== null) {
      const ms = now - state.lastFrame;
      const hidden = state.hiddenAt >= state.lastFrame;
      if (ms <= MAX_INTERVAL_MS) state.frames.push({ group: group(state.settings), ms, at: now });
      else if (!hidden) state.leftOut += 1;
      if (ms > PAUSE_MS && !hidden) {
        const from = state.lastFrame;
        state.pauses.push({
          at: from,
          ms,
          stuck: Math.max(0, ...state.gaps.map((g) => Math.min(g.to, now) - Math.max(g.from, from))),
          swings: state.swings.filter((s) => s.at <= now).length,
          events: state.events.filter((e) => e.at >= from - PAUSE_LEAD_MS && e.at <= now),
        });
      }
    }
    state.lastFrame = now;
    requestAnimationFrame(onFrame);
  };
  requestAnimationFrame(onFrame);
  // A timer shows whether the page's own code was stuck during a pause, or only its drawing.
  const beatTimer = setInterval(beat, 20);

  const timeInput = (pressed, by) => {
    const at = group(state.settings);
    requestAnimationFrame((next) => {
      requestAnimationFrame((drawn) => {
        const swing = { group: at, by, at: pressed, next: next - pressed, drawn: drawn - pressed, longestAfter: null };
        state.swings.push(swing);
        // The longest frame in the second after the input, to tell a one-off hitch from slow input.
        setTimeout(() => {
          const later = state.frames.filter((f) => f.at > pressed && f.at <= pressed + HITCH_WINDOW_MS);
          swing.longestAfter = Math.max(0, ...later.map((f) => f.ms));
        }, HITCH_WINDOW_MS + 50);
      });
    });
  };
  const onKeyDown = (event) => {
    if (!state.running || event.repeat) return;
    state.lastInput = { at: event.timeStamp, kind: `key ${event.code}` };
    note(event.timeStamp, `key ${event.code}`);
    if (event.code === "Space") timeInput(event.timeStamp, "Space");
  };
  // Which half a touch at `x` starts in: the right half and the exact middle swing with "left_loads";
  // the left half and the middle swing with "right_loads" (spec 006 contracts/touch-input.md).
  const inSwingHalf = (x) => {
    const middle = innerWidth / 2;
    return state.settings.touch_zones === "right_loads" ? x <= middle : x >= middle;
  };
  const onPointerDown = (event) => {
    if (!state.running) return;
    if (event.pointerType === "touch") {
      state.lastInput = { at: event.timeStamp, kind: "touch" };
      note(event.timeStamp, inSwingHalf(event.clientX) ? "tap in the swing half" : "tap in the load half");
      if (inSwingHalf(event.clientX)) timeInput(event.timeStamp, "touch");
      return;
    }
    if (event.button !== 0) return;
    state.lastInput = { at: event.timeStamp, kind: "mouse" };
    note(event.timeStamp, "click");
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
      for (const what of Object.keys(SETTING_NAMES)) {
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

  // What the game asks of the browser's sound and graphics, to name what a pause was busy with.
  const restores = [];
  const wrap = (type, name, make) => {
    const original = type?.prototype?.[name];
    if (typeof original !== "function") return;
    type.prototype[name] = make(original);
    restores.push(() => {
      type.prototype[name] = original;
    });
  };
  const timed = (what) => (original) =>
    function (...args) {
      const at = performance.now();
      const result = original.apply(this, args);
      note(at, typeof what === "function" ? what(this, args) : what, performance.now() - at);
      return result;
    };
  // The game sends sound in a steady stream of short pieces, silent or not, so only the first and the
  // slow ones are told. Recording once with the game muted shows whether a sound matters.
  for (const [type, name, what] of [
    [window.AudioBufferSourceNode, "start", "sound sent"],
    [window.BaseAudioContext, "createBuffer", "sound buffer made"],
  ]) {
    let first = true;
    wrap(type, name, (original) =>
      function (...args) {
        const at = performance.now();
        const result = original.apply(this, args);
        const took = performance.now() - at;
        if (first || took >= SLOW_CALL_MS) note(at, first ? `${what}, the first` : what, took);
        first = false;
        return result;
      });
  }
  wrap(window.AudioContext, "resume", timed("audio resumed"));

  const GL = window.WebGL2RenderingContext;
  const programs = new Map();
  const drawn = new Set();
  const draw = { program: null, blend: false, blendBy: "", cull: false, depth: false };
  const label = () => {
    const look = draw.blend ? "see-through" : "solid";
    return `first draw: program ${programs.get(draw.program) ?? "?"}, ${look}`;
  };
  wrap(GL, "useProgram", (original) =>
    function (program) {
      if (program && !programs.has(program)) programs.set(program, programs.size + 1);
      draw.program = program;
      return original.call(this, program);
    });
  for (const [name, on] of [["enable", true], ["disable", false]]) {
    wrap(GL, name, (original) =>
      function (what) {
        if (what === GL.BLEND) draw.blend = on;
        if (what === GL.CULL_FACE) draw.cull = on;
        if (what === GL.DEPTH_TEST) draw.depth = on;
        return original.call(this, what);
      });
  }
  wrap(GL, "blendFuncSeparate", (original) =>
    function (...args) {
      draw.blendBy = args.join();
      return original.apply(this, args);
    });
  for (const name of ["drawArrays", "drawElements", "drawArraysInstanced", "drawElementsInstanced"]) {
    wrap(GL, name, (original) =>
      function (...args) {
        const id = programs.get(draw.program) ?? "?";
        const key = `${id}|${draw.blend ? draw.blendBy || "on" : "off"}|${draw.cull}|${draw.depth}`;
        const isNew = !drawn.has(key);
        const at = performance.now();
        const result = original.apply(this, args);
        const took = performance.now() - at;
        if (isNew) drawn.add(key);
        if (isNew) note(at, label(), took);
        else if (took >= PAUSE_MS / 4) note(at, `slow draw: program ${id}`, took);
        return result;
      });
  }
  wrap(GL, "linkProgram", timed("program linked"));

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
    const dropped = intervals.filter((v) => v > DROPPED_MS).length;
    return `| ${label} | ${(total / 1000).toFixed(1)} s | ${fps.toFixed(2)} | ${ms(quantile(intervals, 0.5))} | ${ms(
      quantile(intervals, 0.95),
    )} | ${ms(Math.max(0, ...intervals))} | ${dropped} | ${(smooth * 100).toFixed(1)}% | ${pass(smooth >= 0.95)} |`;
  };

  // The pauses, first in the report: what spec 010 looks for on the owner's iPhone.
  const pauseLines = () => {
    const lines = [`**Pauses over ${PAUSE_MS} ms** (spec 010 SC-006; time when the page was hidden is left out)`, ""];
    if (!state.pauses.length) return [...lines, `No pause over ${PAUSE_MS} ms.`, ""];
    const seconds = (at) => `${((at - startedAt) / 1000).toFixed(2)} s`;
    lines.push("| # | Began | Length | Code stuck | Swing inputs so far | What happened, from 0.5 s before it (time from its start) |");
    lines.push("|---|-------|--------|------------|---------------------|-------------------------------------------------------------|");
    state.pauses.forEach((p, i) => {
      const told = p.events.map((e) => {
        const took = e.ms >= SLOW_CALL_MS ? ` [took ${e.ms.toFixed(0)} ms]` : "";
        return `${Math.round(e.at - p.at)} ms: ${e.what}${took}`;
      });
      const shown = told.length > 24 ? [...told.slice(0, 24), `and ${told.length - 24} more`] : told;
      lines.push(`| ${i + 1} | ${seconds(p.at)} | ${p.ms.toFixed(0)} ms | ${p.stuck.toFixed(0)} ms | ${p.swings} | ${shown.join("; ") || "nothing"} |`);
    });
    return [...lines, ""];
  };

  const report = () => {
    const lines = [];
    const groups = [...new Set(state.frames.map((f) => f.group))];
    lines.push(
      `Recorded ${new Date().toISOString().slice(0, 16).replace("T", " ")} with \`tests/t062-perf-console.js\` (${SCRIPT_VERSION}).`,
    );
    lines.push(
      `Browser: ${navigator.userAgent}. Viewport ${innerWidth}x${innerHeight}, device pixel ratio ${devicePixelRatio}, screen ${screen.width}x${screen.height}. Touch zones ${state.settings.touch_zones}.`,
    );
    lines.push("");
    lines.push(...pauseLines());
    lines.push(`**Frame rate** (SC-007, spec 001 SC-003: 60 displayed FPS; pass when at least 95% of frames take 16.7 ms or less, with ${(SMOOTH_MS - 16.7).toFixed(1)} ms allowed for timestamp jitter)`);
    lines.push("");
    lines.push(`| Theme / camera | Sampled | FPS | p50 | p95 | Max | Frames > ${DROPPED_MS} ms | Frames <= ${SMOOTH_MS} ms | Result |`);
    lines.push("|----------------|---------|-----|-----|-----|-----|------------------|-------------------|--------|");
    for (const name of groups) lines.push(frameRow(name, state.frames.filter((f) => f.group === name)));
    if (groups.length > 1) lines.push(frameRow("all", state.frames));
    if (state.leftOut) lines.push("", `${state.leftOut} frame(s) over ${MAX_INTERVAL_MS / 1000} s are not in this table; see the pauses.`);
    lines.push("");
    lines.push("**Swing feedback latency** (SC-007, spec 001 SC-004: within 100 ms; keydown to next frame, and to the frame after it)");
    lines.push("");
    lines.push("| Theme / camera | Inputs (Space / click / touch) | Next frame p50 / max | Drawn p50 / p95 / max | Result |");
    lines.push("|----------------|--------------------------------|----------------------|-----------------------|--------|");
    for (const name of [...new Set(state.swings.map((s) => s.group))]) {
      const swings = state.swings.filter((s) => s.group === name);
      const next = swings.map((s) => s.next);
      const drawn = swings.map((s) => s.drawn);
      const worst = Math.max(...drawn);
      lines.push(
        `| ${name} | ${swings.filter((s) => s.by === "Space").length} / ${swings.filter((s) => s.by === "click").length} / ${swings.filter((s) => s.by === "touch").length} | ${ms(quantile(next, 0.5))} / ${ms(Math.max(...next))} | ${ms(quantile(drawn, 0.5))} / ${ms(
          quantile(drawn, 0.95),
        )} / ${ms(worst)} | ${pass(worst <= BUDGET_MS)} |`,
      );
    }
    const slow = state.swings.filter((s) => s.drawn > BUDGET_MS);
    if (slow.length) {
      lines.push("");
      lines.push("Inputs over budget (seconds after the script started; the longest frame in the next second shows a hitch):");
      lines.push("");
      lines.push("| Input | At | Theme / camera | Next frame | Drawn | Longest frame in next 1 s |");
      lines.push("|-------|----|----------------|------------|-------|---------------------------|");
      for (const s of slow) {
        lines.push(
          `| ${s.by} | ${((s.at - startedAt) / 1000).toFixed(1)} s | ${s.group} | ${ms(s.next)} | ${ms(s.drawn)} | ${ms(s.longestAfter ?? NaN)} |`,
        );
      }
    }
    lines.push("");
    lines.push("**Theme, interface-size, and camera switches** (SC-010, spec 005 SC-006: fully visible within 100 ms of the input)");
    lines.push("");
    lines.push("| # | Setting | From -> to | Input | Input to applied | Input to visible | Longest frame in next 1 s | Result |");
    lines.push("|---|---------|------------|-------|------------------|------------------|---------------------------|--------|");
    state.switches.forEach((s, i) => {
      lines.push(
        `| ${i + 1} | ${SETTING_NAMES[s.what]} | ${s.from} -> ${s.to} | ${s.by} | ${ms(s.applied)} | ${ms(
          s.visible,
        )} | ${ms(s.longestAfter ?? NaN)} | ${pass(s.visible !== null && s.visible <= BUDGET_MS)} |`,
      );
    });
    if (!state.switches.length) lines.push("| - | no theme, size, or camera change recorded | | | | | | |");
    lines.push("");
    lines.push("Partially restyled frame seen by eye: _record yes/no_.");
    const text = lines.join("\n");
    console.log(text);
    return text;
  };

  const stop = () => {
    state.running = false;
    clearInterval(beatTimer);
    restores.forEach((restore) => restore());
    document.removeEventListener("visibilitychange", onHide);
    document.getElementById("derby-perf-report")?.remove();
    Storage.prototype.setItem = originalSetItem;
    window.removeEventListener("keydown", onKeyDown, true);
    window.removeEventListener("pointerdown", onPointerDown, true);
    console.log("derbyPerf stopped.");
  };

  // The report over the page, with a Copy button: for phones, which have no console.
  const show = () => {
    document.getElementById("derby-perf-report")?.remove();
    const box = document.createElement("div");
    box.id = "derby-perf-report";
    box.style.cssText =
      "position:fixed;inset:0;z-index:9999;display:flex;flex-direction:column;gap:8px;padding:12px;background:#111;color:#eee;font:16px sans-serif";
    const text = document.createElement("textarea");
    text.readOnly = true;
    text.value = report();
    text.style.cssText = "flex:1;font:12px monospace;background:#222;color:#eee";
    const row = document.createElement("div");
    const button = (name, act) => {
      const made = document.createElement("button");
      made.textContent = name;
      made.style.cssText = "font:inherit;padding:10px 24px;margin-right:12px";
      made.addEventListener("click", () => act(made));
      row.append(made);
    };
    button("Copy", (made) => {
      // Pages opened over plain http have no clipboard, so fall back to selecting the text.
      const select = () => {
        text.focus();
        text.setSelectionRange(0, text.value.length);
        made.textContent = document.execCommand("copy") ? "Copied" : "Now copy the selected text";
      };
      if (!navigator.clipboard) return select();
      navigator.clipboard.writeText(text.value).then(() => {
        made.textContent = "Copied";
      }, select);
    });
    button("Close", () => box.remove());
    box.append(row, text);
    document.body.append(box);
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

  window.derbyPerf = { report, show, stop, blankCheck, state };
  console.log(
    `derbyPerf ${SCRIPT_VERSION} recording (theme ${state.settings.theme}, size ${state.settings.ui_size}, camera ${state.settings.camera_view}, touch zones ${state.settings.touch_zones}). ` +
      "Play a round (swing with Space, a click, or a tap in the swing half), switch theme, size, and camera (C or Settings), then run copy(derbyPerf.report()).",
  );
})();
