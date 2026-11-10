# Q-10 review: code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean.

Findings:
- src/ui/tabs.rs:~57 (`sync_table`) — `table.sql().ok()` builds a full `String` and compares it, per call; the card has it run every frame. Allocation on a hot path; fine at current size, so only note it: compare without building if it shows up in a profile.
- src/ui/tabs.rs:~185 (`open_table`) — `query.sql().unwrap_or_default()` silently swallows an `Err` into an empty editor. A fresh query has no filters so it cannot fail today; an `expect`-free alternative is to document that in the comment. Taste, not a defect.
- src/ui/tabs.rs:~44 (`order: Option<(usize, bool, Vec<u32>)>`) — anonymous 3-tuple, read by position at every use. A small struct would name the fields. Taste; shape is dictated by the card.

No dead code, no `#[allow]`, borrows used (`as_ref`, `is_some_and`, `let ... else`), `same_table` takes references.

VERDICT: accept

KANBAN-DONE Q-10
