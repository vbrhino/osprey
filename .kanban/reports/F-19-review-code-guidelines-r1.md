# F-19 review — code-guidelines, round 1

fmt, clippy `-D warnings` and `cargo test -q` are clean.

## Findings

- src/ui/app/details.rs:11-16 + src/ui/app/view.rs:503-507 — `load_details` only returns early for `Loading` and `Ready`, and `Failed` is deliberately asked for again. It runs every frame while the Details tab is shown. A failed answer (`Failed`) is re-requested on the next frame: `Loading` -> `TableDetailsFailed` -> `Failed` -> re-ask, without end. Each cycle sends a command to the DB thread and runs the full catalog query set, and each event wakes a repaint. A permanent error (not found, no permission) becomes a tight request loop. Fix: retry only on an explicit user action (or on tab re-entry), not per frame; no test covers the `Failed` path.
- src/db/catalog.rs:`table_details` — `size` is computed with `?` on the permission check and the size query. Size is the only part that must degrade; an error in `HAS_PERMS_BY_NAME`/`dm_db_partition_stats` fails the whole view instead of falling back to the row count. Minor, same defect class as the fallback criterion.
- src/ui/details_view.rs:`Details` lives in the view module, but `Tab` (tabs.rs) and the app layer depend on it — a state type in a draw module. Taste only; no action required.

## Not findings
- No `#[allow]`, no dead code, borrowing is idiomatic (`&[ForeignKey]`, `&str`).

VERDICT: rework

KANBAN-DONE F-19
