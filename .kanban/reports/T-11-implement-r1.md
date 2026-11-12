# T-11 implement r1

## Changed
- New `src/ui/app/events.rs`: `drain_events`, `apply_event`, `file_catalog`, `streaming`, `begin_set`, `add_rows`, `finish_tab`, `show_plans` (in `impl App`), plus free fns `append_rows`, `set_at`. Bodies unchanged; visibility raised to `pub(super)` (needed by app.rs, connection.rs, tests).
- `src/ui/app.rs`: those items removed, `mod events;` added. No test file touched.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1265 passed).

## Open
- Acceptance "app.rs <= 720 lines" NOT met: app.rs is 831 lines (was 1252). The named move list only frees ~421 lines; 111 more must leave app.rs. Candidates left in app.rs: `save_tabs`/tab-persistence methods, quick-search/palette methods (`run_palette`, `apply_palette`), free helpers (`editor_caret`, `byte_at`, `chars_between`, `open_store`, `cached_objects`, ...). Needs a decision / scope extension.
- Moved `use super::*;` in events.rs (glob) rather than explicit imports.

KANBAN-BLOCKED T-11 — app.rs is 831 lines after the specified move, acceptance needs <= 720; scope must name further items to move.
