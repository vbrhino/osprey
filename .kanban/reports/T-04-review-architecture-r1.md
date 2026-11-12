# T-04 review — architecture (r1)

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass (1227 passed).

Acceptance criteria:
- `conn_tree.rs` has no `Kind::`/`caps()` in production code: met. `Kind::Mssql` remains only in the test fixture (src/ui/conn_tree.rs:396, :414) — a constructor, acceptable.
- `Kind::tree()` exhaustive match used by `Tree::new`: met (src/engine/mod.rs, src/ui/tree.rs).
- Redis link holds no `Explorer`: met, and covered by `each_engine_holds_only_its_own_tree`.
- Existing tree tests: only constructors/accessors edited; call-site edits in catalog.rs/es.rs are forced by the `Option` accessors.

Findings:
- src/ui/tree.rs:64 — `keys_mut` has no caller outside the new test — dead surface — the card names it, so keep; no action.
- src/engine/mod.rs:23 — new `TreeKind` enum beside `Tree` — slight duplication of the discriminant — needed for the AC's `Kind::tree()`; no action.

Threading/scope: no channel or thread changes; no Cargo.toml/lib.rs changes; only `ui/mod.rs` gets `pub mod tree;`. No over-engineering.

VERDICT: accept

KANBAN-DONE T-04
