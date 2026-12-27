# Floating miniplayer

Status: implemented (`FloatingPlayer.svelte`, `floatingPlayer.svelte.ts`). How to use it is in [library.md](library.md). Still to check by hand: the installed PWA, Edge, and how the window behaves over other apps.

## Purpose

The desktop web app and installed PWA should offer a compact, always-on-top playback controller that stays available while using other applications. It is separate from the existing bottom player and expanded Listening Room. The design follows DroppedNeedle's existing visual language, not another service's interface.

## First release

- Add an accessible pop-out control to the desktop player when Document Picture-in-Picture is available.
- Display the current artwork, title, artist, previous, play/pause, next, seek and volume controls. Show additional controls only when supported by the current session and the available space.
- Adapt to a narrow horizontal window or a larger artwork-focused window. Let the browser manage resizing and window placement.
- Synchronise with the current queue, progress, playback status, track and volume. Opening or closing the window must not pause, restart or duplicate playback.
- Treat the floating miniplayer as the active playback control surface while it is open. Do not display a second equivalent transport, seek or volume control in the main bottom player or expanded Now Playing view. Collapse the bottom player to a small status/restore affordance, reclaim its unused screen space and keep existing navigation and non-duplicated tools (such as queue, lyrics and sound settings) accessible. Do not hide essential controls that the miniplayer does not provide.
- Offer a clearly labelled return-to-main-player action that closes the floating window without stopping audio and restores the normal main player. Closing the floating window using the browser's close control does the same. Preserve the existing explicit stop playback action; distinguish it from closing the floating window.
- Provide a control to focus the originating app; focusing it alone must not restore duplicate playback controls. If unsupported, leave the normal in-app player unchanged; do not claim an ordinary popup is always-on-top.

## Technical approach

Use the standard Document Picture-in-Picture API with feature detection in a secure context and invoke `requestWindow()` directly from the user's activation. Reuse Svelte 5 components, DN tokens and the UI kit; mount a dedicated compact view in the PiP document with a correctly scoped component lifecycle and app context. Share the original `playerStore` and existing seek, transport and volume actions. Never create another audio element, queue, backend endpoint or authentication session. Keep the existing two-deck transition engine intact. Honour shared-queue locks and unseekable streams using the same state and restrictions as the bottom player.

Load the app's own styles in the PiP document and preserve theme and base-path behaviour; respect the existing CSP without broadening the policy or introducing inline script/style exceptions. Report actionable launch failures through the existing UI. Use one authoritative presentation mode in the player UI, driven by the actual PiP window lifecycle. Switch to floating mode only after the window and view are successfully opened; on failure keep the main player available. Release the PiP component, listeners and theme observers on the window's `pagehide`, on player teardown and on sign-out; restore regular controls as appropriate. Ensure reopening works and no orphan window or stale state remains. Prefer a minimal component and no new dependencies.

Reference: [Document Picture-in-Picture API](https://developer.chrome.com/docs/web-platform/document-picture-in-picture). Use the standard API directly; no Spotify-specific implementation or design assets are required.

## Verification before merging

- Extend the existing player browser journey with a mock PiP window to verify the feature's supported/unsupported paths and playback continuity, lifecycle and shared-queue restrictions. Establish that the new assertions fail before implementing.
- Run the player browser specs, frontend type check and lint per `contracts/frontend.md` and `AGENTS.md`.
- Manually verify real always-on-top behaviour in Chrome and Edge on Windows, both in the browser and installed PWA; resize the window and switch tracks, pause/resume, seek and change volume in each view.
- Verify the main player and expanded Now Playing view do not duplicate the floating transport, seek and volume controls. Test returning to the main player, browser close, failed launch, navigation and preservation of access to queue, lyrics and sound settings without interrupting playback.
- Exercise theme changes, base-path deployments, sign-out, closing/reopening the PiP window, streams that cannot seek, shared queue restrictions and player stop. Verify no CSP violations and no second audio stream.
- Document the user-facing feature when implementation lands. Do not merge until the automated checks pass and the real PiP behaviour has been tested.
