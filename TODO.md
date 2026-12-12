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
