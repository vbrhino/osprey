# R-14 review — code-guidelines, round 1

fmt, clippy `-D warnings` and tests pass; no `#[allow]`, no dead code, no needless clones.

Findings:
- src/es/readonly.rs:~118 and tests `name` (~395) — the `Method` → "GET"/… match is written twice (prod `method_name`, test `name`) — the inverse of `method_of` in console.rs sits in a third place; a `Method::as_str` next to `method_of` would serve all three and the test helper could go. Taste-level; `Method` lives in R-13's file, so the gate-local fn is defensible.
- src/es/readonly.rs:~63 — `has_scroll`/`percent_decode` allocate a `String` per query pair; cold path (once per user request), no action.
- src/es/readonly.rs:~84 — `segments[at..].join("/")` allocates once per request; cold path, no action.

No defects in this facet.

VERDICT: accept

KANBAN-DONE R-14
