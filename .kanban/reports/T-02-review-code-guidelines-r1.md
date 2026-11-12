# T-02 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass.

Findings:
- src/ui/complete.rs:477-491 — `Needle` keeps both `chars` and `ascii` for ASCII filters (double storage); the `chars` vec is only needed on the non-ASCII path. Taste, not a defect.
- src/ui/complete.rs:549 (`label` in `objects_in`) — one reused `String`, no per-object alloc; no `format!`/`to_lowercase` left in the per-object path (`fold` only lowercases non-ASCII). No action.

No defects: no `#[allow]`, no dead code, borrows used, `ascii_class` slicing is bounds-safe (`last` guard), new test covers the limit early stop.

VERDICT: accept
KANBAN-DONE T-02
