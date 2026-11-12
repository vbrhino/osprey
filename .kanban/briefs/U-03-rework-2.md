# U-03 — Connections and History/AI panels collapse and come back

You implement card U-03 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/U-03-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner feedback (2026-11-12): History/AI and the connections panel should be collapsible, and clearly expandable again.

## Working rules
- Commit after every step that compiles.
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`.

## Boundaries
`src/ui/app/**`, `src/ui/theme.rs` (icon_button), `src/store/settings.rs`, one UAT step.

## Acceptance criteria
- [ ] kittest: `Hide connections` collapses the left panel, `Show connections` brings it back at its old width; same for the right panel
- [ ] the expand strip is visible and clickable while collapsed (UAT screenshot)
- [ ] the shortcuts toggle (test); the state survives a restart (store test)

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# U-03 review — test-coverage, round 1

Findings:

1. src/ui/app.rs:404-410 (+ tests/layout.rs, store/settings.rs tests) — "state survives a restart" is only tested at the `Store` round-trip. Nothing builds an `App` from a store that already holds a folded panel. Bugs that pass every test: `App::new` ignoring the stored state (`folded` returns false, or reads the wrong name, e.g. swapped `CONNECTIONS_PANEL`/`SIDE_PANEL`), or `set_folded` never writing. (The shortcut test does cover the write side.) The acceptance criterion needs an App-level restart test: seed the store with `panel_collapsed("connections", true)`, construct the app on it, assert `connections_folded` and that `Show connections` is rendered and `Hide connections` is not.

2. src/ui/app/tests/layout.rs:196-231 — "unfolds at its old width" never drags. The width is the default, so a fold/unfold that drops a user-dragged width and falls back to the default (`CONNECTIONS_WIDTH`/`SIDE_WIDTH` via `fit_panel`) would still pass. The card says "at its old width". Add a drag of the panel edge (as the existing drag tests do), fold, unfold, and assert the dragged width.

3. src/ui/app/tests/layout.rs:196-231 — the loop never asserts that the strip is the *only* thing left, or that the other panel is untouched by folding one. Folding the left panel also moving the right width is not caught. Minor; assert the other side's width is unchanged.

4. src/store/settings.rs:8,182-202 — panel state is stored as pseudo `db_settings` rows with `server_name = ""`. No test that a real database key cannot collide with or surface such a row (e.g. a `DbKey { "", "connections" }`) and nothing asserts panel rows stay out of `confirm_writes` consumers. Low risk; the store test only checks panel-vs-panel independence. Also the doubled `set_panel_collapsed(.., true)` call tests upsert, which is fine, but the comment on the test ("or folding one panel folds the other") is the only claim of the second assertion.

5. src/ui/app/view.rs:set_folded — the error branch (`settings_error = "panel state is not saved: …"`) is untested. The suite already has a "db_settings refuses inserts" fixture (tests/mod.rs:810); one test would pin that a failing save is surfaced but the panel still folds.

6. tests/uat/panels.rs — `#[ignore]` UAT covers the strip visibility criterion via `sees_exactly`, but it checks label presence only, not that the strip is on screen / clickable beyond `click`. Acceptable for the UAT criterion; screenshot step exists. No finding beyond noting it was not run here.

Shortcut test (layout.rs:233-260) is sound: it fails if Alt is swallowed by the plain shortcut, and covers toggle-back and the stored value. Not covered: Cmd+Alt+B first with both panels open (order dependence) — optional.




