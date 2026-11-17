# Y-41 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean. No `#[allow]` added.

Findings (taste-level, none blocking):
- src/ui/key_view.rs:70 — `show_filter` returns `Option<String>` (clones the filter on Enter) but the only caller (src/ui/app/view.rs:1378) uses `.is_some()` — return `bool`; avoids a needless `String` allocation and a misleading API.
- src/ui/key_view.rs:~118 — header label `"#"` is a literal while sibling names (`MEMBER`, `SCORE`, `INDEX`) are consts; add a const for consistency.
- src/kv/reply.rs (`page_command`) — `match filter { "" => .., filter => .. }` shadows the binding; `if filter.is_empty() { String::new() } else { format!(..) }` is plainer.
- src/kv/reply.rs (list shaping) — `range` is tested twice (spec, then number); could compute an offset (`start + index + u64::from(!range)`) once. Minor.

VERDICT: accept

KANBAN-DONE Y-41
