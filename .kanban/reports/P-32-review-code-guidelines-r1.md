# P-32 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: clean (live tests ignored).

Findings:
- src/db/catalog.rs:224-228 — the `sys.sql_modules` OUTER APPLY (replacing `OBJECT_DEFINITION`) and src/ai/runner.rs:629-642 (idle-timeout test timings) are beyond the card's scope ("any other change to the definition or catalog queries" is out of scope; the Scope names only `GROUP BY i.name`). Not a Rust-idiom defect; scope call belongs to the functional reviewer.

No Rust-idiom defects in the diff: no clones, allocations, dead code, or `#[allow]`; tests assert the generated SQL consistently.

VERDICT: accept

KANBAN-DONE P-32
