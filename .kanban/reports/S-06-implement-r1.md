# S-06 implement r1

## Changed
- `src/db/health.rs` (new): eight fixed DMV queries run one by one (`read`), `SqlHealthRaw`, pure `assess`; a permission refusal (errors 229/230/262/297/300/916) becomes `n/a (needs <permission>)`, other errors fail the read.
- `src/db/mod.rs`: `pub mod health`.
- `src/db/protocol.rs`: `Command::Health`.
- `src/db/worker.rs`: `Command::Health` handler (outside the read-only gate; `HealthFailed("not connected")` without a connection).
- `tests/live.rs`: two live tests (master + user db items; restricted login gets `n/a (needs VIEW SERVER…)` while other figures report).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1001 unit tests pass).
Live on 14330: both health tests pass.

## Open
- Figures are for the connection's current database (volumes, data, log, recovery, backups).
- Non-permission query errors fail the whole read with `HealthFailed`.
- Disk headline text is `<label> <value>` (e.g. `disk /data 8 % free of 50,0 GB`); S-10 may shorten it.

KANBAN-DONE S-06
