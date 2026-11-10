# N-14 — Store: favorite tables per database

You implement card N-14 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/N-14-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/store/favorites.rs` exactly as in `.kanban/architecture.md`.

## Constraints
- `INSERT OR IGNORE` / `DELETE`; one query for `favorite_tables` ordered by database, schema, name, folded
  into the `BTreeMap`.

## Pointers
- `src/store/db.rs` (schema).

## Boundaries
Only `src/store/favorites.rs`.

## Acceptance criteria
- [ ] `set_favorite_table(key, t, true)` twice keeps one row; `false` removes it; removing a missing one is Ok
- [ ] `favorite_tables(server)` groups by database, each list sorted by schema then name, and never returns another server's favorites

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
# N-14 review — test-coverage, round 1

Checked: `git diff build...HEAD` (only `src/store/favorites.rs`); `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` all green (5 new tests pass).

## Findings

- `src/store/favorites.rs:137` (`unstarring_removes_only_the_one_table`) — every star in the fixture is on `example.test`, so a DELETE that drops `server_name = ?` from its WHERE still passes; the test comment claims it catches "a DELETE keyed on less than all four columns", but it only catches three of the four. — Unstarring `master.dbo.Orders` on one server would silently unstar the same table on every other server, and no test fails. Fix: add a star `("other.example.test", "master", dbo.Orders)` to the fixture and expect it to survive.

AC coverage otherwise:
- star twice keeps one row: `starring_a_table_twice_keeps_one_star` fails on a plain `INSERT`.
- unstar of a missing star is Ok: `unstarring_a_table_that_is_not_starred_is_ok`.
- grouping by database, sorted by schema then name: `favorite_tables_groups_by_database_and_sorts_each_list_by_schema_then_name` fails on a wrong map key, swapped schema/name columns or `ORDER BY name`.
- server isolation on read: `favorite_tables_never_returns_another_servers_stars` fails without the `server_name` filter, and an unknown server returns an empty map.



