# Q-22 — Redis key tree

You implement card Q-22 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Q-22-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/key_tree.rs` as in the section `Connections, table tabs, look, Redis` of `.kanban/architecture.md`.

## Pointers
- `src/ui/explorer.rs` (request/apply/pending pattern and its tests).

## Boundaries
`src/ui/key_tree.rs`, `src/ui/mod.rs`.

## Acceptance criteria
- [ ] `children(keys, "user:")` of `user:1`, `user:2:cart`, `user:2:prefs`, `order:9` → Key `1`, Folder `2` (prefix `user:2:`, count 2); folders first, then keys, each sorted
- [ ] `request(prefix)` returns `Scan` once per prefix until answered or failed (pending tracking like `Explorer::request`, tested); `apply` stores only an awaited answer
- [ ] `show`: the root lists `children(keys, "")`; a folder expands without a new scan when its prefix lies inside an already complete scan, else it scans its prefix; a key shows its type in weak text; a click on a key returns `Open(key)`; an incomplete scan shows `more keys exist — narrow the prefix`
- [ ] a filter box scans `<text>` as prefix on Enter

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

## Overseer steer (round 2)
The previous session wrote `src/ui/key_tree.rs` (committed as WIP) and stopped without a report; it does not
compile. Fix it, keep its structure, then add the tests the criteria ask for:
- `key_tree.rs:256` and `:261`: missing lifetime specifier on the return type
- `key_tree.rs:61`: mismatched types; `:242`: `match` arms of different types
- `key_tree.rs:265`: `is_prefix_of` does not exist on `String`; use `str::starts_with`
Compile first (`cargo check`), then tests, then the full verify. Keep functions small; report when done.

## Overseer steer (round 3) — supersedes round 2
`src/ui/key_tree.rs` now compiles and clippy is clean (committed as WIP); it has no tests and fmt is dirty.
Do not rewrite the module. Do only this, in this order, and commit after each step:
1. `cargo fmt`; commit.
2. Add the tests the acceptance criteria name: `children` grouping/sorting; `request` once per prefix and
   `apply` only for an awaited prefix; a folder inside a complete scan expands without a new `Scan`; a key
   click returns `Open(key)`; the incomplete-scan note; Enter in the filter box scans that prefix.
   Mirror the egui test style of `src/ui/explorer.rs` tests. Fix the code only where a test exposes a bug.
3. Full verify, commit, report. You have 25 minutes: keep the tests short.

## Overseer steer (round 4) — supersedes rounds 2 and 3
The module and seven tests are committed. Remaining: `cargo test` fails to compile with
`E0515 cannot return value referencing temporary value` at `src/ui/key_tree.rs:381` (a test helper). Fix it
(return owned values), run the tests, fix what they expose, full verify, commit, report.
Edit files with your edit/write tool, never with a long heredoc in bash: that call hung last round.


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# Q-22 review — test-coverage (r1)

fmt, clippy, `cargo test` all green (829 passed).

Findings:

1. src/ui/key_tree.rs:~430 (`children_groups_on_the_colon_with_folders_first`) — the input is already in sorted order for both folders (2, 3) and keys (1, 9), so the test passes if the BTreeMap sort is replaced by first-seen order. AC "each sorted" is not tested. Fix: put the input out of order (`user:9` before `user:1`, `user:3:a` before `user:2:cart`).
2. src/ui/key_tree.rs:~430 — `children(keys, "")` (the root listing, used by `show`) is never tested directly; the prefix `""` and a key equal to the prefix itself (`user:` under `user:`, empty name) are uncovered edge cases of the pure helper.
3. src/ui/key_tree.rs:~478 (`a_prefix_is_scanned_once_until_it_is_answered`) — only the Ready path of "until answered or failed" is checked after apply; the Failed → re-request path is covered in the next test, fine. But a second `apply` of an already-answered event (duplicate/stale after Ready) is not asserted to return false; `store` only matches `Loading`, a bug accepting any state would pass.
4. src/ui/key_tree.rs:`covering` — "closest complete scan" (`max_by_key` on prefix length) and "an incomplete ancestor is skipped" are untested. Only one complete scan exists in any test, so choosing the shortest or an incomplete ancestor would pass. This is pure, testable logic (`source`/`covering`) behind the AC "expands without a new scan when inside an already complete scan, else scans".
5. src/ui/key_tree.rs:enter test — asserts only that `Scan("user:")` is sent; not that the root then lists `children(keys, "user:")` (the `self.root` assignment). A bug that scans the prefix but keeps rendering the old root passes. Also Enter on an already-scanned prefix (no second scan) and Enter with empty text are not covered.
6. src/ui/key_tree.rs:`reset` — public, no test. A bug leaving `scans`/pending ids in place (or not clearing `root`/`filter`) passes; Q-23 depends on it for new connections.
7. src/ui/key_tree.rs:`show_node` failed-retry (`header_response.changed()` + `Failed`) — no test that collapsing/expanding a failed folder re-sends the scan, nor that the failure message is shown. `changed()` on a CollapsingHeader response may never fire, in which case the retry promised by the docs is dead; the `request` half is tested, the wiring is not.




