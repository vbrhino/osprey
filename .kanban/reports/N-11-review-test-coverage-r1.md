# N-11 review — test-coverage, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q store::profiles` (8 passed).

## Findings

- `src/store/profiles.rs:211` — the update path only checks `name` and `host`. If a column is missing from the `ON CONFLICT … DO UPDATE SET` list (environment, port, database, user, trust_cert, encrypt, read_only, folder), the test still passes. The round-trip test (`:256`) only inserts. — The criterion "with `Some(id)` updates that row" covers every field, and a column missing from SET is the likeliest bug in that upsert: an edited profile would keep its old environment, for example prod shown as dev, or keep its old `read_only`. Fix: in the update test, change every field, including `database` `Some`→`None`, and compare the whole `Profile`.
- `src/store/profiles.rs:305` — no two profiles in the ordering test share both folder and environment, so the name tie-break is never used. Sorting by `(folder, environment)` alone still passes, because the sort is stable and rows come back in insertion order. — The criterion says "then name". Fix: add two profiles with the same folder and environment, inserted with their names in reverse order.
- `src/store/profiles.rs:380` — the delete test stores only one row. `DELETE FROM profiles` without its `WHERE` would also pass. — The criterion says "removes the row", meaning that row only. Deleting every profile when the user removes one loses data. Fix: save two profiles, delete one, and assert that the other remains.

VERDICT: rework
KANBAN-DONE N-11
