# V-03 review — code-guidelines (r1)

fmt, clippy `-D warnings`, `cargo test -q` all green. No `#[allow]`, no new deps, no unwrap outside tests.

- src/ui/app/paused.rs:~168 — `question != COUNTING && ui.button(YES)` decides on rendered text; fragile, couples logic to a display string. Match on `Count::Counting(_)` instead (e.g. `counting` bool from the pause) — why: renaming the label silently enables Yes mid-count.
- src/ui/app/paused.rs:~163 — `question_of` allocates a `String` every frame (`to_owned`/`format!`) for the constant cases. Return `Cow<'static, str>` or draw per `Count` arm — why: per-frame allocation on the UI path; taste-level.
- src/ui/app/paused.rs `start_count` — `contains_key(&id)` then `self.session_passwords[&id].clone()`: double lookup plus panicking index. Use `if let Some(p) = self.session_passwords.get(&id)` — why: idiomatic, no index panic path.
- src/ui/app/paused.rs `start_count` — password/database resolution duplicates what connect/run paths already do (check for an existing helper that builds the run ConnConfig). If one exists, reuse; if not, fine — why: duplicate credential logic drifts.
- src/db/count.rs `spawn` is `pub` beyond the signatures in `.kanban/architecture.md` (no count entry there); required by tests/live.rs, so acceptable, but confirm architecture.md is updated if the brief requires it.
- src/db/worker.rs — `CONNECT_TIMEOUT`, `ConnectError`, `connect` widened to `pub(super)`; minimal, ok.

VERDICT: accept
KANBAN-DONE V-03
