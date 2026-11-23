# Phase 0 Research: Browser Home Run Derby

## Bevy Version

**Decision**: Use Bevy 0.20.1.

**Rationale**: Cargo registry metadata reports 0.20.1 as the current package release. Pinning it avoids
drift while retaining an integrated ECS, 3D rendering, input, state, audio, and WebAssembly target path.

**Alternatives considered**: A smaller custom `wgpu` renderer was rejected because it would increase
low-level rendering and web lifecycle work. An established JavaScript game engine was rejected because the
project's learning and portability goals require Rust game logic.

## Web Packaging

**Decision**: Use Trunk 0.22.2 for development serving and release packaging.

**Rationale**: Trunk produces the WASM binding, JavaScript loader, static assets, and relative-path site
bundle with a short configuration surface.

**Alternatives considered**: A hand-written `wasm-pack` plus `esbuild` pipeline adds flexibility but more
commands and failure points. `wasm-bindgen` alone does not provide the desired development server and
asset pipeline.

## Rust and Rendering Targets

**Decision**: Compile shared logic for the native Linux desktop target and `wasm32-unknown-unknown`.

**Rationale**: Native builds make iteration and unit testing fast, while the WASM target remains the product
baseline. Browser rendering is limited to features supported by the chosen supported browsers and avoids
runtime asset downloads outside the static bundle.

**Alternatives considered**: Browser-only development would make rule testing and visual iteration slower.
A native-first release with a late web port conflicts with the browser-first constitution.

## Timing Model

**Decision**: Use a fixed gameplay update step for pitch, swing-window, and ball-flight rules.

**Rationale**: A fixed step makes identical input timelines produce identical rule outcomes and prevents
frame-rate variation from changing contact timing. Visual interpolation may smooth presentation without
altering rules.

**Alternatives considered**: Frame-counted timing is simpler but changes outcomes across frame rates.
Elapsed wall-clock timing alone complicates deterministic tests and pause behavior.

## Offline PWA Caching

**Decision**: Precaches the application shell and caches successfully requested game assets at runtime.
Navigations use network-first with shell fallback; versioned cache activation deletes stale app caches.

**Rationale**: Trunk emits hashed filenames, so runtime caching avoids maintaining a fragile manual list of
WASM and generated JavaScript filenames. The shell itself remains stable and can be explicitly precached.

**Alternatives considered**: No service worker was rejected because offline operation is required. Workbox
would reduce custom cache code but adds another JavaScript dependency and build stage before the project
has demonstrated a need for it.

## GitHub Pages Paths

**Decision**: Build with a relative public URL (`./`) and use relative references in manifest and shell assets.

**Rationale**: A repository Pages site is normally served from a subpath, so absolute root paths would work
locally but break after deployment.

**Alternatives considered**: Hard-coding the repository name is less portable and would require rebuilding
for forks or renamed repositories.

## Local Storage

**Decision**: Store settings and one local record in browser storage, treating every read/write as optional.

**Rationale**: Persistence is useful but must never block the game. A versioned JSON value keeps migration
simple without requiring a database abstraction for two small records.

**Alternatives considered**: IndexedDB is more robust at scale but unnecessary for tiny values. Remote storage
would require a backend and violate the current client-only scope.

## Supported Browser Baseline

**Decision**: Validate Chrome 140+ and Firefox 141+ on a desktop with four CPU cores, 8 GB RAM, integrated
graphics, and a 1280x720 viewport.

**Rationale**: This gives the performance criteria a concrete, reproducible baseline while keeping the
support promise narrower than "all browsers."

**Alternatives considered**: Supporting mobile and Safari now adds touch layout, audio, fullscreen, and GPU
matrix work before the core loop has been proven.
