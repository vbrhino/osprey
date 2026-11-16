# Y-23 review r1 — code-guidelines

fmt, clippy `-D warnings`, `cargo test -q`: all clean (1630 passed). No `#[allow]`, no dead code.

Findings:
- src/ui/app/panels.rs (`open_new_query_tab`, `running_in`) — `context.database.clone()` allocates a `String` only to compare it with `database` — borrowing is blocked by the later `&mut self` call, so compute the bool first: `let moves = self.link(profile_id).and_then(|l| l.session.context.as_ref()).is_none_or(|c| c.database != database);` then `if moves { self.send_to(..) }`. Minor (menu click, not hot path); taste-level.

No defects in this facet.

VERDICT: accept

KANBAN-DONE Y-23
