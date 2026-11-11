# F-19 review — architecture, round 2

Checked `git diff 294b59f...HEAD` (a119358); fmt, clippy `-D warnings` and tests pass.

## Round 1 finding
- Per-frame retry of `Failed` details: fixed. `load_details` now skips `Failed`; a click on the Details tab (src/ui/app/view.rs ~502) resets `Failed` to `None`, so one fresh request follows. New test `a_failed_details_load_is_asked_again_only_by_a_click` covers no per-frame request and one request per click.

## New defects from the fix
- None. `table_size` falls back to the `sys.partitions` row count when `measured_size` errors (permission or query failure); only a failing fallback propagates. Scope unchanged: no other module, no `Cargo.toml`.

VERDICT: accept

KANBAN-DONE F-19
