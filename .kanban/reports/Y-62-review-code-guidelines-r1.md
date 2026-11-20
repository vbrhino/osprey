# Y-62 review — code-guidelines (r1)

`cargo fmt --check` and `cargo clippy --all-targets -D warnings` are clean. No `#[allow]`, no dead code found. Tests not run.

Findings (all taste-level, none a defect):

- src/ui/app/run.rs `slow_question` — `facts.clone()` copies the `Vec<String>` of lead columns on every click, only to read it. Borrow it instead: take `self.settings.slow_rows` first, then borrow the tab's facts.
- src/ui/app/run.rs `slow_asked` / `keep_slow_ok` / `slow_table` — every `slow_ok.contains` lookup allocates three `String`s to build the `SlowTable` key. It happens once per run; a nested set or a small key struct would avoid it. Low priority.
- src/ui/app/run.rs `run_guarded(sql, slow: Option<(String, String)>)` — the `(reason, database)` tuple says nothing at the call site, and `ask` takes a third tuple. A small struct would read better. Taste.
- src/engine/event.rs `Event::SlowFactsFailed.message` — the handler discards it (`{ request_id, .. }`), so the field is never read. Either log it or drop it. Other `*Failed` events surface theirs.
- src/ui/settings.rs:8-9 — two separate `use crate::store::settings::{..}` lines; merge them.
- src/sql/slow.rs — `.collect::<Vec<&Filter>>()` only to test `is_empty()` and `.any(..)`. Can stay an iterator, or `.any()` over the filtered iterator.

VERDICT: accept
KANBAN-DONE Y-62
