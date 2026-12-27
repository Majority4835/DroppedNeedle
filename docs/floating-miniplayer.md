# Floating miniplayer

Status: proposed feature on `feature/floating-miniplayer`. Not yet implemented.

## Purpose

The desktop web app and installed PWA should offer a compact, always-on-top playback controller that stays available while using other applications. It is separate from the existing bottom player and expanded Listening Room. The design follows DroppedNeedle's existing visual language, not another service's interface.

## First release

- Add an accessible pop-out control to the desktop player when Document Picture-in-Picture is available.
- Display the current artwork, title, artist, previous, play/pause, next, seek and volume controls. Show additional controls only when supported by the current session and the available space.
- Adapt to a narrow horizontal window or a larger artwork-focused window. Let the browser manage resizing and window placement.
- Synchronise with the current queue, progress, playback status, track and volume. Opening or closing the window must not pause, restart or duplicate playback. Closing the regular player continues to follow its existing stop semantics.
- Provide a control that returns focus to the originating app. If unsupported, leave the normal in-app player unchanged; do not claim an ordinary popup is always-on-top.

## Technical approach

Use the standard Document Picture-in-Picture API with feature detection in a secure context and invoke `requestWindow()` directly from the user's activation. Reuse Svelte 5 components, DN tokens and the UI kit; mount a dedicated compact view in the PiP document with a correctly scoped component lifecycle and app context. Share the original `playerStore` and existing seek, transport and volume actions. Never create another audio element, queue, backend endpoint or authentication session. Keep the existing two-deck transition engine intact. Honour shared-queue locks and unseekable streams using the same state and restrictions as the bottom player.

Load the app's own styles in the PiP document and preserve theme and base-path behaviour; respect the existing CSP without broadening the policy or introducing inline script/style exceptions. Report actionable launch failures through the existing UI. Release the PiP component, listeners and theme observers on the window's `pagehide`, on player teardown and on sign-out. Ensure reopening works and no orphan window or stale state remains. Prefer a minimal component and no new dependencies.

Reference: [Document Picture-in-Picture API](https://developer.chrome.com/docs/web-platform/document-picture-in-picture). Use the standard API directly; no Spotify-specific implementation or design assets are required.

## Verification before merging

- Extend the existing player browser journey with a mock PiP window to verify the feature's supported/unsupported paths and playback continuity, lifecycle and shared-queue restrictions. Establish that the new assertions fail before implementing.
- Run the player browser specs, frontend type check and lint per `contracts/frontend.md` and `AGENTS.md`.
- Manually verify real always-on-top behaviour in Chrome and Edge on Windows, both in the browser and installed PWA; resize the window and switch tracks, pause/resume, seek and change volume in each view.
- Exercise theme changes, base-path deployments, sign-out, closing/reopening the PiP window, streams that cannot seek, shared queue restrictions and player stop. Verify no CSP violations and no second audio stream.
- Document the user-facing feature when implementation lands. Do not merge until the automated checks pass and the real PiP behaviour has been tested.
