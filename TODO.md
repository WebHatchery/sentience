# Sentience TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Add visible simultaneous movement and action controls.** `src/game.rs` currently polls
  keyboard-only movement, jump, crouch, Interface, route ability, and Retry. Add toolkit touch
  controls with correct held/released behaviour and update prompts to name them.

- [x] **P1 - Add persisted Settings and Fullscreen.** Sentience installs the
  shared full-window Settings page with fullscreen enabled. During play, Esc
  opens the pause menu; Settings opens the editor; Apply/Cancel returns to
  pause, and Resume returns to play. The toolkit persists applied preferences.
  Sentience has no separate title screen; browser fullscreen was not tested.

- [ ] **P1 — Validate campaign order and movement tuning before play.** Extend `src/data.rs` to
  check campaign order/count and movement/balance ranges; reject invalid content with actionable
  source paths.

- [ ] **P1 — Exercise both route endings and failure recovery.** Use local agent-driven input for
  stealth, consoles, route abilities, capture/retry, and final encounters; reproduce any unreachable
  exit or input conflict before changing rules.

- [ ] **P2 — Move authored levels and tuning into typed data.** Externalize layouts, guards,
  setpieces, and upgrade/combat values from `src/levels.rs`, level modules, `entities.rs`,
  `progression.rs`, and `state.rs`; keep simulation definitions and rendered positions aligned.

- [ ] **P2 — Finish UI input and text ownership.** Replace duplicated button/choice-card interaction
  in `src/ui.rs` with shared release-based helpers; load labels, objectives, endings, and world text
  through validated assets.

- [ ] **P2 — Split state responsibilities and migrate retained suites.** Add a library seam, extract
  simulation/persistence and guard-builder responsibilities, and move policy-eligible source-local
  suites into `tests/`. Verify restored sessions reject malformed/unsupported payloads without
  changing the active run.

## Desktop resolution

- [x] **P2 - Verify the default desktop size and Settings page.** A fresh hidden
  native launch with no size overrides and isolated `LOCALAPPDATA` reports a
  1904x1022 client inside a 1920x1061 decorated window on a 1920x1080 display.
  A windowed 1920x1080 client request exceeds the available work area and is
  clamped; keep the default request and do not force fullscreen or change the
  display. In the size-matched hidden capture, Macroquad/Win32 report the
  client as 1904x1022; PNG IHDR is 1888x983 for gameplay and 1904x1022 for
  pause/Settings. The Settings screenshot shows the full-window page and
  fullscreen Off. `VirtualUi` maps gameplay pointer input; Settings entry/return
  is covered by the shared menu tests. No live pointer clicks were injected.

## UI Simplification

Use Carriage Run’s Routes screen as a composition reference. Give the current
choice room, show one selection in depth and leave the artwork exposed.
On dense views aim to cut roughly half the default facts and seven in ten
ornaments. Make lighter cuts on sparse views. Preserve the art, palette,
type, atmosphere, focus cues, danger signals and control sizes.

These are design findings from source and selected snapshots in
`docs/verification/`. Treat fit and input risks as checks pending live
reproduction. For each task compare before and after at desktop and minimum
size, including the embedded browser canvas. Try long translated labels and
enlarged text. Verify selection, disclosure, dismissal and recovery by touch
without hover. Reflow before shrinking anything. Leave options alone.

### P1

- [ ] **Stealth and traversal** (`src/ui.rs`, `src/world_render.rs`).
  Help and Prank totals repeat Moral Load. Remove header counters, asset count,
  version, slot list and empty status frames from play. Let the sector fill the
  freed rail. Keep objective, tool readiness, guards and exit lock readable. Check
  first crate and final core.

- [ ] **System decision** (`src/ui.rs`).
  The side summary competes with two choice cards. Suppress it and the redundant
  open-status strip. Align environmental effect, crew response and permanent
  consequence under each choice. Defer route history. Test Helpful to Gremlin
  switch, locked choice and cancel.

### P2

- [ ] **Abilities and saves** (`src/ui.rs`, `src/state.rs`).
  Move cloak and pulse formulas into tapped inspection and remove inactive ability
  boxes. Keep current route, usable ability and cooldown beside a visible control.
  Open slots separately. Check missing save and cooldown.

- [ ] **Capture and ending** (`src/ui.rs`).
  Remove duplicate background phase labels and extra panel backing. Retain capture
  cause or final narrative beside retry or new session. Defer deaths and run
  totals. Check long ending and repeated capture.
