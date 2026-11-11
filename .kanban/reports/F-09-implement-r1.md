# F-09 implement r1

## Changed
- `src/ui/app/plan_file.rs` (new): `PlanFiles` (showplan bytes per tab id + injectable file dialogs), `open_plan_file`, `open_plan_dialog`, `open_dropped_plans`, `save_plan_dialog`, `save_plan_to`. Decodes UTF-8 (BOM ok) and UTF-16 (SSMS).
- `src/ui/app.rs`: `plan_files` field; `show_plans` keeps the received XML bytes; `ui()` handles dropped files and a top File menu bar.
- `src/ui/app/view.rs`: `show_menu` (File → Open plan…).
- `src/ui/app/export.rs`: "Save plan…" button when the Plan tab is on screen.
- `src/ui/app/tests/plan.rs`: 3 tests (saved bytes == received XML; UTF-16 file opens with no command sent and saves back byte-identical; malformed/missing file → message, no new tab, no panic).

## Behaviour
- Save writes the stored bytes verbatim; several documents → `name.sqlplan`, `name-2.sqlplan`, …
- Open/drop: new tab, Plan view selected, no connection or command needed. Errors go to the status line (`<file> is not a readable plan: …`).
- `Plan` struct untouched (kept XML in App, keyed by tab id) to stay within boundaries.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1122 passed, 0 failed).

## Open
- Stale per-tab XML entries are not removed when a tab closes (small leak, unreachable).
- No UI snapshot/UAT of the File menu run.

KANBAN-DONE F-09
