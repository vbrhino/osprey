# F-09 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy `-D warnings` and tests pass. Only `src/ui/app/*` and `app.rs` touched; no Cargo.toml/lib.rs change; `rfd` already a dependency; no new threads/channels; file I/O is a single synchronous read/write on a user action (same pattern as the existing dialogs).

- src/ui/app/plan_file.rs:46 `PlanFiles.documents` — entries are never removed when a tab closes — the raw XML of every closed tab stays in memory for the session. Prune on tab close, or hold the bytes on the tab. Minor.
- src/ui/app/plan_file.rs:19-43 `Dialog` (fn-pointer seam) — doc says "a test replaces them" but no test does; the tests call `open_plan_file`/`save_plan_to` directly — unused abstraction. Plain calls to `rfd` (as `export.rs::save_dialog` does) would do. Taste-level.
- src/ui/app/plan_file.rs:~128 `save_plan_to` clones all documents before writing — borrow-only needed (take `id`, iterate, set error after). Taste-level.

No real defects in this facet.

VERDICT: accept
KANBAN-DONE F-09
