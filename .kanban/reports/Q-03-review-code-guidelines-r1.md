# Q-03 review: code-guidelines, r1

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green (624 passed). No `#[allow]` added. No test fn added or removed. Only remaining glyph in `src/ui` outside comments: test data at `src/ui/grid.rs:285` (out of scope).

Findings (non-blocking, taste):
- src/ui/explorer.rs:~497 — `UNSTAR.to_owned()` allocates a `String` only to match the `format!` arm — could be `Cow`; context-menu path, not hot — negligible.
- src/ui/explorer.rs:532 — `object_label` takes a `TextStyle` param and builds a `LayoutJob` per row per frame for starred objects — fine for the few starred rows; no action.

No actionable defects.

VERDICT: accept

KANBAN-DONE Q-03
