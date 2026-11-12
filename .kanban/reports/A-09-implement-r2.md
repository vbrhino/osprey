# A-09 implement r2

## Changed
- `src/ui/app.rs`: prune on start moved into `with_worker` (testable), failure ignored — no longer written to `store_error` (architecture #1).
- `src/ui/settings.rs`: retention saved on `drag_stopped`/`lost_focus`, hover text says 0 keeps all and stars stay (#2, #4).
- `src/ui/app/ai.rs`: `ai_context` doc reworded.
- Tests added: sharing-flag round trip (`store/ai.rs`), v5 upgrade backfill (`store/db.rs`), one-flag-each and plan-prompt prompts, retention reaches store + start prunes (`ui/app/tests/ai.rs`), settings checkbox test extended to the sharing flags, `HGETALL`/nil not masked (`kv/reply.rs`), 90-day boundary and garbage setting (`store/history.rs`).
- `ui/app/tests/accessibility.rs`: seeded history uses current time (start now prunes).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open
- Not changed (taste): empty-string server sentinel, `to_ascii_lowercase` allocation, `.ok()` on retention read, `Settings.history_retention_days` copy.
- `architecture.md` still lacks the new public items (overseer).

KANBAN-DONE A-09
