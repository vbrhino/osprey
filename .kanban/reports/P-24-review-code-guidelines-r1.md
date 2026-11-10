# P-24 review — code-guidelines (r1)

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean; no `#[allow]` added.

## Findings

1. src/ui/app.rs:235 — `rows.clone()` of every `Event::Rows` chunk, only so `Session::apply` can read `row_count()` — full arena copy of every chunk on the hottest path; the comment's "worth the copy" is not true: the count is all the session needs. Give `Session` a count-only entry (e.g. `fn add_rows(&mut self, query_id, n: u64)` using `accepts`) or read `row_count()` before `add_rows` moves the chunk, and call that. (Real defect: needless allocation on a hot path.)
2. src/ui/app.rs:505 — `tab_address` uses `std::ptr::from_ref(tab).addr()` as tab identity — a `Vec<Tab>` address moves on `remove`/push and can be reused by a different tab after close+add: closing a tab before the active one resets `tab`/`widths`/`cell`/`query_sql` (and drops the plan error) of the surviving tab; a new tab can inherit stale widths/cell. Give `Tab` an id (counter in `Tabs`) and compare that.
3. src/ui/app.rs:510-540 — `set_at`, `set_of`, `slot_index`, `slot_count` take `&mut Tab` though only `set_at` mutates; this forces `&mut self` on read-only paths (`show_status`, `query_status`, `show_result_menus`, `copy_set`). Add `Tabs::active_ref(&self)` / `running_ref` and take `&Tab`. `slot_index` returning `0` for `Plan` is an arbitrary arm; callers never use it for `Plan`.
4. src/ui/app.rs:288 — `streaming`: `if matches!(..) { Some(tab) } else { None }` → `.filter(|tab| matches!(tab.status, Status::Running { .. }))`.
5. src/ui/app/run.rs:742,764 — identical 4-line "another query is running" guard in `run` and `explain` (also `run_error = None`); extract one `fn refused_while_running(&mut self) -> bool`.
6. src/ui/app/view.rs:911 — `result_slots` builds a `Vec<(ResultsTab, String)>` with `format!` every frame, even when nothing changed; acceptable for UI, but `Plan` label `to_owned()` could be a `Cow`/`&'static str`. Low priority.

## Verdict

VERDICT: rework

KANBAN-DONE P-24
