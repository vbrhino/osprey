# P-23 — Editor tabs with their own results and pinned sets

You implement card P-23 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-23-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/tabs.rs` as in `.kanban/architecture.md`. Result rows live **only** in tabs (the
session keeps no rows after P-24): one owner, no double memory.

## Boundaries
Only `src/ui/tabs.rs`.

## Acceptance criteria
- [ ] `new(saved)` restores titles and SQL, at least one tab (`Query 1`)
- [ ] `add` appends `Query N` (lowest free N) and selects it; `close` of the last tab leaves one empty tab; closing the running tab keeps `running` pointing at nothing (its results are dropped)
- [ ] `start(query_id)` marks the active tab running and clears its sets and plans (not its pinned sets); `running(id)` returns that tab only for the current id; `finish` clears `running`
- [ ] `pin(i)` copies set `i` of the active tab into `pinned` titled `Result i — HH:MM`; pinned sets survive later runs
- [ ] `saved()` returns title + editor text per tab in order
- [ ] the tab strip: click selects, `×` closes, `+` adds, double-click renames inline; the running tab shows a spinner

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
# P-23 review — test-coverage, round 1

Scope: `git diff build...HEAD` = `src/ui/tabs.rs` only. `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` (19 tab tests) all green.

Each finding was checked as a mutation against the current tests: the mutation still passes.

## Findings

- `src/ui/tabs.rs:94` — no test closes the only tab **while it runs**. Mutation: delete `self.running = None;`, and the suite still passes. Then `running(id)` hands the fresh empty `Query 1` the closed query's rows. This is where two AC items meet ("close of the last tab leaves one empty tab" and "closing the running tab keeps `running` pointing at nothing"). `closing_the_only_tab_leaves_one_empty_tab` never calls `start`, and `closing_the_running_tab_leaves_no_query_running` uses two tabs. Fix: a test that calls `start(7)` on one tab, then `close(0)`, then asserts `running(7).is_none()`.
- `src/ui/tabs.rs:101` — no test closes the active tab when it is the right-most one. Mutation: drop `.min(self.tabs.len() - 1)`, and every test passes. In the app, `active()` then panics with index out of bounds the first time the user closes the last tab in the strip, which is the most common close. Closing the active tab in the middle (active should move to the next tab) is also untested. Fix: with three tabs, `select(2)`, `close(2)`, assert that the active tab is `Query 2`. Also `select(1)`, `close(1)`, assert that the active tab is the former `Query 3`.
- `src/ui/tabs.rs:102-106` — no test closes a tab to the **right** of the running tab, so the `running => running` arm is never checked. A rewrite that decrements on any index other than the running one passes every test and sends rows to the wrong tab. Fix: start in tab 0, `close(1)`, and assert that `running(id)` is still tab 0.
- `src/ui/tabs.rs:448` (`pin_copies_the_set_titled_by_number_and_minute`) — the test uses one set and index 0. So `sets.first()` in place of `sets.get(set_index)`, or a hard-coded `"Result 0"`, both pass. The AC is "`pin(i)` copies set `i`". Fix: push two sets, call `pin(1)`, and assert the label `Result 1` and the second set's cell.
- `src/ui/tabs.rs:460` — `clock.len() == 5` only checks the length, not `HH:MM`. `%M:%S`, for example, passes. Fix: check that the clock parses as `NaiveTime::parse_from_str(clock, "%H:%M")`, or compare it with `Local::now().format("%H:%M")` and allow for a minute rollover.
- `src/ui/tabs.rs:332-333` — the second half of `new_starts_with_one_empty_query_tab` (`set_text` and then `saved`) does not test `new`. It repeats `saved_returns_every_tab_in_order_with_its_own_text` and catches no extra bug. Drop it.
- `src/ui/tabs.rs:235-243` — the rename commit logic (trim the title, ignore an empty one) is pure, but it sits inside `show_bar`, so it cannot be tested. Today it is exempt as drawing code. Moving it into a `rename(index, title)` method would make the AC's "double-click renames inline" testable for empty and whitespace titles. This one is not blocking.



