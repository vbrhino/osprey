# Q-25 — App: local sort of query results off the UI thread

You implement card Q-25 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-25-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Local sort for free query tabs as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md`.

## Constraints
- `src/ui/app.rs` is the struct, `new`/`with_worker`, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing (move, don't add, there).
- Commit after every step that builds, so a timeout keeps the progress.
- Mirror `src/ui/app/export.rs` (thread + channel + stale check) for the sort job.

## Boundaries
`src/ui/app/**`.

## Acceptance criteria
- [ ] `Sort(col)` on a free query tab cycles asc → desc → off on that tab's `order`; the permutation comes from `model::sort::sort_order` on a short-lived thread with a clone of the set, delivered over a channel like exports (tested with a fake: the result lands on the tab that asked, a stale result for another set or tab is dropped)
- [ ] while the tab's query runs, `Sort` is ignored
- [ ] the grid, the cell viewer, row copy and export of that set use the permutation (tested for the cell viewer and export)
- [ ] running the tab again clears its order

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

### architecture
# Q-25 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy -D warnings and tests pass (743 passed). Files touched stay inside `src/ui/app/*`; no new traits/generics; `std::sync::mpsc` and a short-lived thread like export; UI never blocks.

## Findings

- src/ui/app/view.rs:~468 (`order: order_of(tab)`), src/ui/app/export.rs (`copy_set`, `write_export`, `show_cell_viewer`) — the permutation is per tab (`Tab.order`) but is applied to every result slot (`Set(n)`, `Pinned(n)`), while `Asking.slot` is only used to drop stale answers. Sort `Set(0)`, then switch to `Set(1)` or a pinned set: the grid, cell viewer, copy and export of that other set are drawn through set 0's permutation (wrong rows; indices beyond a shorter set's row count; the header arrow is shown on a set that was never sorted). Violates "display order is what the user sees and gets". Fix: store which slot the order belongs to (e.g. in the order tuple or a sibling field on Tab/App) and have `order_of` return it only for that slot, or clear/ignore it when `self.tab` differs from the sorted slot. Add a test: sorted set 0, view set 1, assert natural order in grid, viewer and export.
- src/ui/app/sort.rs:70 (`sort_request`) — click on a slot whose column is not the sorted one, or on another slot than the sorted one, cycles from the other slot's order (`tab.order` consulted regardless of slot): clicking `qty` in set 1 after sorting `qty` in set 0 turns it descending / off instead of starting ascending. Same root cause as above.

## Not findings
- Single `Option<Asking>` (one pending sort at a time, newer click replaces older) is fine and matches the stale-drop criterion.



