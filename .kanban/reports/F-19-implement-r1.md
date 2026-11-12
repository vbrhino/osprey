# F-19 implement r1

## Changed
- `src/db/catalog.rs`: `TableDetails`, `DetailColumn`, `IndexDetail`, `ForeignKey`, `TableSize`, `table_details()`; fixed catalog SELECTs (columns+default+identity, indexes keys/includes/unique/filter, FKs out/in with all pairs, triggers, size). Size: `HAS_PERMS_BY_NAME(... 'VIEW DATABASE STATE')` → partition stats, else `sys.partitions` row count only. Unit tests: composite FK fold, key/include split, fallback avoids DMV.
- `src/db/protocol.rs`, `src/db/worker.rs`: `Command::TableDetails`, `Event::TableDetails`/`TableDetailsFailed`.
- `src/ui/details_view.rs` (new): `Details` state + `show_details`.
- `src/ui/tabs.rs`: `Tab.details`, `Tabs::awaiting_details`.
- `src/ui/app.rs`, `src/ui/app/details.rs` (new), `src/ui/app/view.rs`: "Details" results tab on table tabs; requested once per tab (retried only after a failure); answer filed by request id.
- `src/ui/session.rs`: new events ignored by session.
- Tests: `src/ui/app/tests/details.rs` (asks once, stale id ignored); `tests/live.rs`: demo_shop.sales.orders, composite FK + INCLUDE + login without VIEW DATABASE STATE.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1189 passed).
Live (port 14330): both new live tests pass.

## Open
- architecture.md has no F-19 signatures; types/commands named by me.
- Type column shows type + nullability together (existing `COLUMN_DETAIL`).

KANBAN-DONE F-19
