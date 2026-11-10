# N-11 — Store: connection profiles without passwords

You implement card N-11 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-11-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/store/profiles.rs` exactly as in `.kanban/architecture.md`: `impl Store { .. }` methods via
`self.conn()`.

## Constraints
- Environment stored as its label. An unknown label loads as `Environment::Production` (prod is the safest
  colour and the UI treats it most carefully).
- Order in SQL is not enough for environment order (labels sort differently): sort in Rust with
  `sort_by(|a, b| (&a.folder, a.environment, &a.name).cmp(..))`.
- `port` as `INTEGER`; a value outside `u16` loads as 0 (the form's validation then rejects it).

## Pointers
- `src/store/db.rs` (schema), `src/conn/config.rs`.

## Boundaries
Only `src/store/profiles.rs`.

## Acceptance criteria
- [ ] `save_profile` with `id: None` inserts and returns the new id; with `Some(id)` updates that row and returns it
- [ ] the password is never written: after saving a profile whose `cfg.password` is `secret`, no column of the file contains `secret`, and `profiles()` returns it empty
- [ ] `profiles()` round-trips every other field (folder, name, environment, host, port, database `None` and `Some`, user, trust_cert, encrypt, read_only)
- [ ] `profiles()` is ordered by folder, then environment (`Local` … `Production`), then name
- [ ] `Environment::label` / `parse` round-trip the five labels `local dev tst acc prod`; an unknown label in the file loads as `Production` (the safe guess)
- [ ] `delete_profile` removes the row; deleting a missing id is Ok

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
# N-11 review — test-coverage, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q store::profiles` (8 passed).

## Findings

- `src/store/profiles.rs:211` — the update path only checks `name` and `host`. If a column is missing from the `ON CONFLICT … DO UPDATE SET` list (environment, port, database, user, trust_cert, encrypt, read_only, folder), the test still passes. The round-trip test (`:256`) only inserts. — The criterion "with `Some(id)` updates that row" covers every field, and a column missing from SET is the likeliest bug in that upsert: an edited profile would keep its old environment, for example prod shown as dev, or keep its old `read_only`. Fix: in the update test, change every field, including `database` `Some`→`None`, and compare the whole `Profile`.
- `src/store/profiles.rs:305` — no two profiles in the ordering test share both folder and environment, so the name tie-break is never used. Sorting by `(folder, environment)` alone still passes, because the sort is stable and rows come back in insertion order. — The criterion says "then name". Fix: add two profiles with the same folder and environment, inserted with their names in reverse order.
- `src/store/profiles.rs:380` — the delete test stores only one row. `DELETE FROM profiles` without its `WHERE` would also pass. — The criterion says "removes the row", meaning that row only. Deleting every profile when the user removes one loses data. Fix: save two profiles, delete one, and assert that the other remains.



