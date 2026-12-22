// Offline cache for the Derby PWA. All URLs resolve relative to this script so the
// game works from any GitHub Pages subpath.
const CACHE_PREFIX = "derby-";
// The deploy workflow stamps the source revision here so each release gets a fresh cache.
const CACHE_VERSION = "dev";
const CACHE_NAME = `${CACHE_PREFIX}${CACHE_VERSION}`;

const SHELL_URLS = [
  "./",
  "./manifest.webmanifest",
  "./icons/icon-192.png",
  "./icons/icon-512.png",
  "./assets/audio/pitch.wav",
  "./assets/audio/swing.wav",
  "./assets/audio/wood_hit.wav",
  "./assets/audio/wood_sweet.wav",
  "./assets/audio/wood_foul.wav",
  "./assets/audio/aluminum_hit.wav",
  "./assets/audio/aluminum_sweet.wav",
  "./assets/audio/aluminum_foul.wav",
  "./assets/fonts/BebasNeue-Regular-subset.ttf",
  "./assets/fonts/BarlowCondensed-SemiBold-subset.ttf",
  "./assets/fonts/DerbyPixel-Regular-subset.ttf",
];

const scopeUrl = (path) => new URL(path, self.registration.scope).href;

// Trunk emits hashed JS/WASM names; read them from the shell instead of hard-coding them.
function generatedUrls(html) {
  const urls = new Set();
  for (const match of html.matchAll(/["'`](\.\/[^"'`?#]+\.(?:js|wasm))["'`]/g)) {
    urls.add(scopeUrl(match[1]));
  }
  return [...urls];
}

self.addEventListener("install", (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE_NAME);
      const shell = await fetch(scopeUrl("./"), { cache: "reload" });
      if (!shell.ok) {
        throw new Error(`Shell request failed: ${shell.status}`);
      }
      const html = await shell.clone().text();
      await cache.put(scopeUrl("./"), shell);
      const fresh = SHELL_URLS.slice(1).map((path) => new Request(scopeUrl(path), { cache: "reload" }));
      // A hashed name never changes its contents, so the copy the page has just downloaded will do.
      await cache.addAll([...fresh, ...generatedUrls(html)]);
      await self.skipWaiting();
    })(),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      const names = await caches.keys();
      await Promise.all(
        names
          .filter((name) => name.startsWith(CACHE_PREFIX) && name !== CACHE_NAME)
          .map((name) => caches.delete(name)),
      );
      await self.clients.claim();
    })(),
  );
});

function isCacheable(response) {
  return response && response.ok && response.type === "basic";
}

async function networkFirstNavigation(request) {
  const cache = await caches.open(CACHE_NAME);
  try {
    const response = await fetch(request);
    if (isCacheable(response)) {
      await cache.put(scopeUrl("./"), response.clone());
    }
    return response;
  } catch (error) {
    const cached = await cache.match(scopeUrl("./"));
    if (cached) {
      return cached;
    }
    throw error;
  }
}

async function cacheFirstAsset(request) {
  const cache = await caches.open(CACHE_NAME);
  const cached = await cache.match(request);
  if (cached) {
    return cached;
  }
  const response = await fetch(request);
  if (isCacheable(response)) {
    await cache.put(request, response.clone());
  }
  return response;
}

async function networkFirstAsset(request) {
  const cache = await caches.open(CACHE_NAME);
  try {
    const response = await fetch(request);
    if (isCacheable(response)) {
      await cache.put(request, response.clone());
    }
    return response;
  } catch (error) {
    const cached = await cache.match(request);
    if (cached) {
      return cached;
    }
    throw error;
  }
}

self.addEventListener("fetch", (event) => {
  const { request } = event;
  if (request.method !== "GET") {
    return;
  }
  const url = new URL(request.url);
  // Cross-origin requests are never cached as game dependencies.
  if (url.origin !== self.location.origin || !request.url.startsWith(self.registration.scope)) {
    return;
  }
  if (request.mode === "navigate") {
    event.respondWith(networkFirstNavigation(request));
  } else if (url.pathname.includes("/initializer-") && url.pathname.endsWith(".js")) {
    event.respondWith(networkFirstAsset(request));
  } else {
    event.respondWith(cacheFirstAsset(request));
  }
});
