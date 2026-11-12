# U-01 implement r1

## Changed
- `src/ui/filter_bar.rs`: chip drawn flat in the wrapped row (no group frame / inner `horizontal`); `end_row()` before a value box that would not fit. Kittest: four chips in 600 pt, every value box inside the panel at full width.
- `src/db/health.rs`: `Last full backup` never or > 7 d (`FULL_BACKUP_MAX_HOURS`) → warn. Table test.
- `src/ui/health_widget.rs`: pill drawn in a scope where `Small` = `Body`; test compares galley font size with a body label.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1268 passed).

## Open
- Chip lost its group frame (needed for wrapping). Filter-bar kittest runs with the accessibility check off: combo/value boxes have no accessible name (pre-existing).

KANBAN-DONE U-01
