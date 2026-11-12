# A-13 implement r5

## Changed
- Merged `build` (F-15 info path, F-06/IO-Time statistics, Messages tab).
- `src/db/worker.rs`: Info items both stream as `Event::Info` and feed `Collected` (for build's end-of-query `Event::Messages`).
- `src/ui/tabs.rs`: one `messages: Vec<TabMessage>` plus build's `statistics`; build's `Vec<String>` field dropped.
- `src/ui/app.rs`: one `ResultsTab::Messages`.
- `src/ui/app/events.rs`, `session.rs`: both event sets handled; `Event::Messages` now only sets `statistics` and selects the tab.
- `src/ui/app/messages.rs`: `show_messages` draws `TabMessage` (info, rows affected, errors) under the statistics summary; duplicate in `view.rs` removed.
- `src/ui/app/tests/messages.rs`: tests send Info + Messages like the worker.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green.

## Open
Info lines travel twice (Info stream, final Messages) for the statistics parse only.

KANBAN-DONE A-13
