# A-09 implement r1

## Changed
- `src/kv/reply.rs`: `CONFIG GET` values of `requirepass`, `masterauth`, `*password*` shown as `***` (array and RESP3 map); unit test.
- `tests/live_redis.rs`: `config_get_requirepass_is_masked` (read-only profile) — passes on 127.0.0.1:16379.
- `src/store/ai.rs`, `src/store/db.rs`: `AiProvider.share_server` / `share_error`; migration 6 (existing local providers keep sharing, others default no) and `app_settings` table.
- `src/ai/context.rs`: `ContextInput.share_server` / `share_error`; server name and error text left out unless set.
- `src/ui/app/ai.rs`, `plan_ai.rs`: context built per provider; plan context never carries an error.
- `src/ui/settings.rs`: two checkboxes per provider, "Keep history for N days" control (`SettingsAction::HistoryRetention`).
- `src/store/history.rs`: `history_retention_days` (default 90, 0 = keep all), `set_history_retention_days`, `prune_history`; starred entries kept. `src/ui/app.rs` prunes on start.
- Tests: prune test, non-local prompt test, migration-version tests updated.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green. Live test run separately — green.

## Open
- Public additions beyond architecture.md (fields, retention methods, SettingsAction variant) were needed; architecture.md not edited.

KANBAN-DONE A-09
