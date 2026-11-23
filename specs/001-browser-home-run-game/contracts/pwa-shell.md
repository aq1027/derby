# Contract: Static PWA Shell

## Purpose

Define the non-game browser boundary required for installation, loading, offline use, and GitHub Pages hosting.

## Document Behavior

- The shell presents a named loading region before game initialization begins.
- The shell uses relative URLs so it works at `/`, `/repository/`, and an arbitrary static preview path.
- Initialization failure replaces the loading region with an actionable retry message.
- JavaScript does not require cross-origin services, API keys, authentication, or remote game assets.

## Manifest

The web manifest exposes:

- a short and full human-readable game name;
- `start_url` and `scope` that remain inside the deployed repository subpath;
- standalone display mode;
- a theme and background color;
- at least 192x192 and 512x512 installable icons.

## Service Worker

- Activation claims clients and removes cache versions owned by the game that are no longer current.
- Navigation requests use network-first loading with a cached shell fallback.
- Same-origin game assets successfully retrieved after installation are cached for offline reuse.
- Service-worker registration uses a relative URL and is limited to secure contexts.
- The service worker never caches cross-origin responses or opaque responses as game dependencies.
- Updating the shell does not require changing its repository path.

## Offline Acceptance

After one complete successful online load:

1. Reloading with networking disabled displays the title screen.
2. A full 10-swing round and restart remain playable.
3. Local preferences and best score remain available when browser storage is available.
4. Missing optional local storage does not prevent step 1 or 2.

## Deployment

- GitHub Pages receives only static files emitted into `dist/`.
- The deployment has no server-side route fallback dependency.
- Generated references are relative or subpath-safe.
- The build output records the deployed source revision for troubleshooting.
