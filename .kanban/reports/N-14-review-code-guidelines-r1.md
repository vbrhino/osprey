# N-14 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/store/favorites.rs`, +251).
Checks: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` green (5 favorites tests).

## Findings

None actionable.

Checked and fine:
- Public items match `.kanban/architecture.md` exactly (`TableRef` derives, both `Store` signatures); no extra public items; each has a one-line `///`.
- Borrowing: SQL params passed as `&str` via `as_str()`, no clones; row mapping allocates only the `String`s the result owns.
- One query, ordered by database/schema/name, folded into `BTreeMap` via `entry().or_default()`; no `if let` chains, no dead code, no `#[allow(..)]`, no `unwrap`/`expect` outside tests.
- Tests at the bottom in `mod tests`, each with a one-line bug comment, only `example.test` hostnames, no test of the private `row_to_starred`.

VERDICT: accept
KANBAN-DONE N-14
