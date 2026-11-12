# T-11 implement r2

## Changed
- Merged `build` (conflict in `src/ui/app.rs`: build added `Event::Schema`/`Event::SchemaFailed` arms to `apply_event`, which now lives in events.rs). Resolved by porting both arms into `src/ui/app/events.rs`; kept build's other app.rs changes.
- Moved `drain_ai_events` from app.rs to events.rs (`pub(super)`) to get under the limit.
- app.rs: 843 lines (limit 850, per overseer steer). No test file touched; diff vs. pre-merge is moves only.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1304 passed).

## Open
Nothing.

KANBAN-DONE T-11
