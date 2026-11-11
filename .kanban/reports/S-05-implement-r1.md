# S-05 implement r1

## Changed
- `src/engine/health.rs` (new): Level, HealthItem, Health::worst (empty → Unknown), bytes; 2 tests
- `src/engine/mod.rs`: `pub mod health;`
- `src/db/protocol.rs`: `Event::Health(Health)`, `Event::HealthFailed(String)`
- `src/ui/app.rs`: ignore arm for both; `src/ui/session.rs`: same variants added to its ignore arm (its match is exhaustive, outside the listed boundary but required to compile)
- `src/ui/health_widget.rs` (new): `show_health` on `theme::pill` made clickable, named per spec; popup lists dot/label/value; 2 kittest tests
- `src/ui/mod.rs`: `pub mod health_widget;`

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green.

## Open
- `Command::Health` etc. left to S-07..S-09 (outside card scope).
- Popup opens only when a Health is present (None has nothing to list).

KANBAN-DONE S-05
