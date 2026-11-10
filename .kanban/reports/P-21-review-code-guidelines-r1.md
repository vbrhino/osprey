# P-21 review — code-guidelines, r1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` all pass (552 passed). No `#[allow]` added, no dead code.

Findings (minor, not blocking):

- src/ui/app.rs:315 (`show_plans`) — `refused` keeps only the last unparsable document's message — with several refused documents the earlier errors are dropped silently. Taste; the status still shows that a plan failed.
- src/ui/app/run.rs:117 (`explain`) — repeats the `decide(...)` call of `run`. Two call sites, so not worth extracting.

VERDICT: accept

KANBAN-DONE P-21
