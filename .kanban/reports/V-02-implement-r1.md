# V-02 implement r1

## Changed
- `src/store/settings.rs`: `DEFAULT_ROW_LIMIT` (100 000), `Store::row_limit` / `set_row_limit`; restart test.
- `src/ui/settings.rs`: `Settings.row_limit`, `Row limit` drag value, `SettingsAction::RowLimit`.
- `src/ui/app.rs`: loads the limit at startup; `paused` map; `mod paused`. (Outside `src/ui/app/**` literally, but it is the module root.)
- `src/ui/app/paused.rs` (new): `Pause`, bar `Paused at N rows — Load N more · Load all · Stop`, Load all plain confirm (`The total is unknown. Load all?`), stop -> `stopped at N rows`.
- `src/ui/app/events.rs`: `Event::Paused` fills the pause; a stopped run's `QueryFailed` is rewritten.
- `src/ui/app/run.rs`: each run starts with allowance = limit (0 -> `u64::MAX`).
- `src/ui/app/view.rs`, `export.rs`: bar in the results area; export menu notes `exports the N loaded rows` while paused.
- `src/ui/app/ai.rs`: stores the `RowLimit` action.
- `src/ui/app/tests/paused.rs` (new), `tests/mod.rs`: 6 tests.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1448 lib tests pass).

## Open
- Stop shows `stopped at N rows` once the worker answers the cancel (the link stays busy and reads `cancelling…` until then).
- Load all is a plain confirm until V-03 adds the count.
- `src/ui/link.rs` untouched: pause state lives on `App`, so no new `Link` field.

KANBAN-DONE V-02
