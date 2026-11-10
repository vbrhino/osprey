# P-22 — Store: saved editor tabs

You implement card P-22 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-22-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/store/tabs.rs` as in `.kanban/architecture.md`.

## Boundaries
Only `src/store/tabs.rs`.

## Acceptance criteria
- [ ] `save_tabs` replaces all rows in one transaction, positions 0..n
- [ ] `tabs()` returns them by position
- [ ] saving an empty list clears them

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
# P-22 review: test-coverage (r1)

`cargo test -q` passes.

## Findings

- src/store/tabs.rs:112 (tests module) — no test for "in one transaction". Replace `unchecked_transaction()` with plain `execute` calls and all four tests still pass. A failure mid-save would then leave the old tabs deleted and the new ones half written. Why it matters: this is the one explicit atomicity criterion. Fix: a test that creates a `BEFORE INSERT ON tabs` trigger with `RAISE(ABORT)` on a chosen title. Save `[ok, bad]` over existing rows, assert `save_tabs` returns `Err`, then assert `rows()` still holds the previous tabs.

## Checked, no finding

- Replace semantics: `save_tabs_replaces_the_tabs_saved_before`. It fails if the DELETE is dropped.
- Positions 0..n in order: `save_tabs_numbers_its_rows_from_zero_in_the_given_order`. It fails on a 1-based or gapped numbering.
- `tabs()` by position: `tabs_returns_the_saved_tabs_by_position`. Rows are inserted out of position order and with titles that sort differently, so it fails on ordering by rowid or by title.
- Empty list clears: `saving_an_empty_list_clears_the_saved_tabs`.
- A title/sql swap in `row_to_tab` or in the INSERT is caught by the assertions that compare `tabs()` with the saved values.




