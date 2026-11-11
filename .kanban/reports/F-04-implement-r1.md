# F-04 implement r1

## Changed
- `diagnostics/redis/{slowlog,clients,commandstats,config}.redis` — new; slowlog = `SLOWLOG GET 128` + `CONFIG GET slowlog-log-slower-than` (second set); commandstats has `delta-key: command`.
- `src/kv/reply.rs` — shapes: `SLOWLOG GET` (id, time UTC, duration_us, command, client), `CLIENT LIST` (one row per client, key=value fields as columns), `INFO commandstats` (command, calls, usec, usec_per_call); 3 unit tests.
- `src/diag/mod.rs` — registers the 4 scripts in `BUNDLED`; test updated (Redis lists 4).
- `tests/live_redis.rs` — `the_bundled_diagnostics_run_on_a_read_only_profile` (16379, read-only, no override).

## Outside the boundary (needed)
- `src/engine/mod.rs` (`check_kv_script`) and `src/kv/worker.rs` (`execute`): skip `#` comment lines. Without this the `#` header of a Redis script is run/refused as a command, so no bundled Redis script could pass the gate. Test added in engine.
- `src/diag/mod.rs` registration (above).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1093 unit tests pass).
Live: `cargo test --test live_redis the_bundled_diagnostics -- --ignored --test-threads=1` on 16379 — passed.

## Open
- Nothing.

KANBAN-DONE F-04
