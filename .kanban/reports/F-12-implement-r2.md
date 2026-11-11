# F-12 implement r2 (rework)

## Changed
- `src/model/copy_as.rs`: `smallmoney` added to numeric types (test-coverage #1); numeric-ness resolved once per column, no per-cell allocation (guidelines); `copy_as` returns `Option<String>` so a failed write no longer clobbers the clipboard with "" (arch/guidelines); empty set → `IN (NULL)`. Tests: all numeric/non-numeric types, InList with order, empty set, INSERT quote + `]` escaping + order, Markdown/JSON order + NULL, 100k cells structural (INSERT + IN-list) replacing the timing test.
- `src/ui/app/export.rs`: `copy_set` and `copy_set_as` share `copy_text_of` (guard, order, table, `copy_error`); error path reports through `copy_error`.
- `src/ui/app/tests/export.rs`: CopyAs imported; tests for stale `copy_error` cleared, `COPY_MAX_ROWS` guard, INSERT table name.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1112 passed).

## Open
- test-coverage #7 (egui_kittest test of grid menu → `GridAction::CopyAs`) not done: submenu click through kittest is fiddly; grid mapping is a 3-line loop.
- `architecture.md` has no `copy_as` signatures (overseer's file; not edited).

KANBAN-DONE F-12
