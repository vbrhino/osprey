# Q-14 review — code-guidelines (r1)

fmt, clippy -D warnings, tests (693) all green. No `#[allow]`, no dead code found.

Findings (all minor, none blocking):

- src/ui/app/run.rs:182-192, 211-217 — refusal block (`last` clone, `start`, restore status, set `run_error`, return) duplicated in `send_run` and `send_explain` — extract a helper (`fn start_tab(&mut self) -> bool`); one place to fix.
- src/ui/app/run.rs:182,211 — `self.session.status.clone()` allocates on every run just to undo `start_query()` on the refusal path — take it only on refusal, or ask `tabs` before `session.start_query()` (also avoids burning a query id on refusal).
- src/ui/tabs.rs:319 — `Vec<usize>` collected every frame in `show_bar` for a `contains` check — small per-frame allocation; `self.running` can be borrowed disjointly from `self.tabs.iter_mut()` (destructure fields) and checked with `.iter().any(..)`.
- src/ui/app.rs:440-445 — `unwrap_or(0)` makes 0 an in-band "no stored profile" id; works while store ids start at 1, but a named const (as `APP_PROFILE` in tests) would state it. Taste.

VERDICT: accept
KANBAN-DONE Q-14
