# T-05 review — architecture, round 1

Checked: `git diff build...HEAD`; fmt, clippy `-D warnings`, `cargo test -q` all green (1258 passed).

Acceptance:
- `TreeAction` has one engine-carrying variant (`Tree { profile_id, ask }`): met.
- `App` has no `databases`, no `key_kinds`; `Tree::databases()` and `KeyTree::kind_of` replace them, and `reset`/link removal clear them with the tree: met.
- Click on key opens the command for its kind: `open_key_tab` reads `kind_of`; existing tests pass: met.

Scope: only tree/app/test files touched; no Cargo.toml, lib.rs or mod.rs. Threading unchanged.

Findings (non-blocking):
- src/ui/app/panels.rs:136 — a read-only lookup goes through `keys_mut` (needs `link_mut`) — a `&self` accessor would be tidier; taste, not a defect.

VERDICT: accept

KANBAN-DONE T-05
