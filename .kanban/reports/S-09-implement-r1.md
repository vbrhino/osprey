# S-09 implement r1

## Changed
- `src/ui/link.rs`: `Backend::health()`, `Link.health`, `Link.health_poll` (`HealthPoll`: asked_at, pending, failed)
- `src/ui/app/health.rs` (new): `tick_health`, `poll_health(now)`, `apply_health`, `restart_health`; 60 s, no ask while pending, reset on `Connected`
- `src/ui/app.rs`: event routing, `tick_health` in `ui()`, `mod health`
- `src/ui/app/view.rs`: `show_health` at the right end of the connection bar (None when last read failed)
- `src/ui/settings.rs`: `Server health` checkbox (`Settings.server_health`, default on; in-memory, not persisted)
- `src/ui/app/connection.rs`, `src/ui/conn_tree.rs` (tests), `tests/mod.rs`: new `Link` fields
- `src/ui/app/tests/health.rs`: 5 tests (poll cadence/pending, reconnect, failure keeps figures, tab switch, setting off)
- `tests/uat/*`: `wait_for_health` before the connected screenshots; new scenario `the_health_pill_lists_the_figures_of_the_server` asserts item `Log`

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1039 lib tests).
UAT command from brief: 10 passed.

## Open
- Setting not persisted across restarts (store has no settings table; migration is outside boundaries).
- Failed read shows grey `?` without popup (show_health signature takes only Option<&Health>).

KANBAN-DONE S-09
