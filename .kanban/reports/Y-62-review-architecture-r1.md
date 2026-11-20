# Y-62 review — architecture facet (r1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green.

Findings
- src/db/catalog.rs:~835 (`table_facts`) / src/ui/app/run.rs `load_slow_facts` — row count is always read with `row_count_query`; the card and architecture say "`DbObject.rows` else `row_count_query`". The explorer already holds `DbObject.rows`, so the extra `sys.partitions` read per tab is redundant and the stated source order is not implemented. Low impact (still one command per tab); either pass `DbObject.rows` into `SlowFacts` and query only when None, or amend the doc. Not a defect in behaviour.
- src/sql/slow.rs:35-48 — `TableFacts` and the UI state enum `SlowFacts` live in `sql::slow` beside the pure rule; architecture names only `slow_reason` and `IndexLeads` there. `SlowFacts` (Loading/Ready/Unknown) is tab state and belongs with `Tab` in `ui/tabs.rs`. Placement nit, no behavioural effect.
- src/ui/app/run.rs `load_slow_facts` — a tab in `Loading` whose connection drops never gets an answer and stays `Loading`, so the guard is silently off for that tab until it is closed (fails open as designed, but no retry on reconnect). Acceptable per "fail open"; noting only.

No threading violations: the facts go through `Command::SlowFacts` on the DB thread, answer via `Event`, UI never blocks. Public signatures `slow_reason` and `IndexLeads` match architecture.md. No changes outside the named modules besides wiring (protocol, worker, event, session, settings, tabs) required by the feature.

VERDICT: accept

KANBAN-DONE Y-62
