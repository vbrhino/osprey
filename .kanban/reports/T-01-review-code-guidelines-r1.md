# T-01 review — code-guidelines (r1)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, new test `a_long_query_ends_left_of_the_run_count`: all pass.

Findings:
- src/ui/history.rs (test, `long_entry()` called twice, once just for `.sql`) — minor taste: builds the entry twice; not a defect.

No `#[allow]`, no dead code, no needless clones added (`&row.preview` borrowed, `.truncate()` used), no `if let` chains. The old trailing right-to-left block is removed, not duplicated.

VERDICT: accept

KANBAN-DONE T-01
