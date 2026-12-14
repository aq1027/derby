// Chromium graphics settings shared by playwright.config.js and fixtures.js.
//
// Headless Chromium's own CPU renderer (SwiftShader) runs the game at 1 to 4 frames a second, so
// taps wait seconds for a frame and a round outlasts any sane timeout. These flags draw WebGL
// through Mesa instead (measured on the WSL2 machine, Pixel 7 landscape at 2.625x):
//
//   SwiftShader (Chromium default)    1.3 fps
//   Mesa llvmpipe (CPU, the default)   13-15 fps, taps answered in about 140 ms, reliable
//   Mesa d3d12 (WSL2 GPU, opt-in)      60 fps, but now and then a page stalls for good
//
// At 13 fps a frame is shorter than Bevy's 250 ms catch-up limit, so game time keeps up with real
// time and a round still takes about 30 seconds. Set DERBY_E2E_GPU=1 to try the GPU under WSL2.

const fs = require("fs");

const useWslGpu = process.env.DERBY_E2E_GPU === "1" && fs.existsSync("/dev/dxg");

const GPU = {
  args: ["--enable-gpu", "--ignore-gpu-blocklist", "--use-angle=gl-egl"],
  env: useWslGpu
    ? {
        ...process.env,
        GALLIUM_DRIVER: "d3d12",
        LD_LIBRARY_PATH: ["/usr/lib/wsl/lib", process.env.LD_LIBRARY_PATH].filter(Boolean).join(":"),
      }
    : undefined,
};

module.exports = { GPU };
