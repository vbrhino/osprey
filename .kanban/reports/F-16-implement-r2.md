# F-16 implement r2

## Changed (tests only; no production code)
- `src/ui/editor.rs`: tests for snippets heading the popup (exact first, before keywords), stop order with `$0` last and literal `$`, template without stops, `set_text` clearing stops, hidden words (string/comment/quoted name incl. doubled closers, dotted word) left as typed, per-engine scope (user snippet of other engine, Redis/Elastic built-ins). Replaced two weaker tests (string/comment `!contains`, redis-only engine) with these.
- `src/store/settings.rs`: unreadable JSON, non-array, bad-engine/missing-field entries are dropped.
- `src/ui/settings.rs`: editing emits only complete rows.
- `src/ui/app/tests/ai.rs`: `SettingsAction::Snippets` writes to the store; startup loads stored snippets into `Settings`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1380 lib tests).

## Open
- Negative-delta path of `follow_stops` (deletion) not tested.
- Finding 2 asked for a direct `parse_template` test; covered through the editor instead (no tests of private helpers).

KANBAN-DONE F-16
