# T-04 review: code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean.

Findings:
- src/ui/tree.rs:50 — `keys_mut` has no caller outside the unit test — dead API in production code; cost is minor (card scope names it explicitly), drop or use it when the Redis path needs it.
- src/ui/tree.rs:41,50,59 — `_ => None` wildcard arms — a fourth variant silently yields None instead of a compile error; acceptable, taste only.
- src/ui/app/everywhere.rs:32, src/ui/app/search.rs:81,111 — read-only lookups now go through `link_mut` because only `*_mut` accessors exist — widens borrows for reads; taste only, no defect.

No clones added, no `#[allow]`, no `Kind::`/`caps()` left in non-test `conn_tree.rs`, `Kind::tree()` match is exhaustive.

VERDICT: accept
KANBAN-DONE T-04
