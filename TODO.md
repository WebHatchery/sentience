# Sentience TODO

Reviewed 2026-11-16 against the current source and project plans. Agent-only work,
ordered by priority: P1 fixes/reliability, then P2 improvements. Verification uses
local builds and agent-driven input; investigation items are not confirmed bugs.

- [ ] **P1 — Add visible simultaneous movement and action controls.** `src/game.rs` currently polls
  keyboard-only movement, jump, crouch, Interface, route ability, and Retry. Add toolkit touch
  controls with correct held/released behaviour and update prompts to name them.

- [ ] **P1 — Add persisted Settings and Fullscreen.** Provide visible entry/return controls, save
  preferences with error feedback, apply native startup settings, and use a browser gesture for
  fullscreen entry.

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

- [ ] **P2 - Verify and fix the actual 1920x1080 client area.** Check the default
  window with a fresh profile and no size overrides. The reference is 1280x720. Check for a capture override before changing startup behavior.
  Correct any mismatch while preserving saved choices and smaller viewports.
  Repeat the hidden capture for `gameplay` at 1920x1080, confirm the PNG
  dimensions and check Settings, gameplay layout and pointer alignment.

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
