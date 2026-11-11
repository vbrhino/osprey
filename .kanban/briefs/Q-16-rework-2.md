# Q-16 — Connections tree: folders, profiles, open connections

You implement card Q-16 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-16-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/conn_tree.rs`. Exact signature for this card:
```rust
pub fn show_tree(ui: &mut egui::Ui, profiles: &[Profile], links: &mut [Link], filter: &mut String,
                 current_db: impl Fn(i64) -> Option<String>) -> Vec<TreeAction>;
```
`Explorer::show` needs favorites and confirm-writes: take them from the `Link`.

## Constraints
- Reuse `crate::ui::profiles::grouped` for the folder grouping if it fits.
- `TreeAction::OpenKey` exists but nothing returns it yet (Q-23).

## Boundaries
`src/ui/conn_tree.rs`, `src/ui/mod.rs`.

## Acceptance criteria
- [ ] folders (collapsible) → profiles: colour dot (`profile_color`), name, environment pill, LOCK icon when read-only, PLUGS_CONNECTED when open
- [ ] expanding a closed profile returns `Connect(id)`; an open profile shows `link.explorer.show(..)` below it and wraps each `ExplorerAction` in `TreeAction::Explorer { profile_id, action }`
- [ ] profile context menu: New query, Connect/Disconnect, Edit, Duplicate, Delete; folder menu: New connection here; the panel has a filter box (matches profile names) and a `New connection` button
- [ ] double-click on a profile returns `NewQuery(id)` (connecting first is the app's job)
- [ ] the grouping (folders sorted, profiles by environment then name, filter) is a pure fn, tested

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
# Q-16 review — test-coverage, round 1

`cargo test -q`: 763 passed. Sort order (folders, environment then name) is covered by `profiles.rs` tests of `grouped`; not a gap.

## Findings

1. src/ui/conn_tree.rs:167-175 (`show_profile` click branch) — no test that a click on the name or arrow of an OPEN profile asks nothing. `!open &&` could be dropped and every test stays green (the double-click test only checks `connects()` empty after the second click, not after the first, and `a_profile_without_a_connection…` is closed). Effect: clicking to collapse an open tree would reconnect every time. Add: open link, click name/arrow, assert `connects()` empty.
2. src/ui/conn_tree.rs:111-119 / 331 — folder collapse/expand untested (AC "folders (collapsible)"). Removing `CollapsingHeader` for a flat label, or `default_open(true)`, fails nothing. Add: click folder header, assert member names no longer painted; click again, painted.
3. src/ui/conn_tree.rs:134-146 — environment pill untested (AC "environment pill"). Dropping `theme::pill(...)` fails nothing; the row test checks lock, plugs and dots only. Assert `Environment::label()` text is painted per row.
4. src/ui/conn_tree.rs:213-235 (`profile_menu`) — right-click test clicks only Delete and Disconnect. New query, Connect, Edit, Duplicate are asserted present but never mapped to their action. Swapping Edit/Duplicate (or Connect/NewQuery) passes. Click each entry and assert its `TreeAction` + id.
5. src/ui/conn_tree.rs:104-108 — folder with empty `folder` string (label `NO_FOLDER`): no test that its menu asks `New { folder: "" }` rather than the label "(no folder)". Test only uses "clients".
6. src/ui/conn_tree.rs:293-302 (`named`/`starts_with`) — only prefix filters are tested ("ORDER", "beta", "cache"). The substring-anywhere branch (`char_indices` loop, e.g. "dev" in "orders dev") and a filter longer than the name are untested; replacing with `starts_with` alone passes. Add a mid-name case.
7. src/ui/conn_tree.rs:~305 `connection_arrived` — "collapsed by the user stays collapsed" (the doc comment's second promise) is untested; only the arrival-opens case is. A version that forces open every frame while connected passes. Add: arrive, click arrow to collapse, next frame no "Databases".
8. Double-click on a CLOSED profile untested: AC says double-click returns `NewQuery(id)` regardless of connection; test only covers open. Minor.

## Not findings
- `a_frame_without_a_press…`, `a_profile_the_store_has_no_row…`, filter-box and wrapping tests each catch a distinct plausible bug.




