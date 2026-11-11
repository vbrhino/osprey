# Q-20 review — architecture, round 1

Checked: `git diff build...HEAD` touches only `src/kv/reply.rs` (new) and `src/kv/mod.rs` (+`pub mod reply;`). `architecture.md` fixes `shape(args: &[String], reply: &redis::Value) -> ResultSet` and `view_command(key: &str, kind: &str) -> String`; both match exactly. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; 14 `kv::reply` tests pass.

Threading: pure functions, no I/O, no channels, no blocking; formatting happens once via `ResultSet::push_cell` into the arena (matches the performance rules).

Findings (minor, none blocking):
- src/kv/reply.rs:~124 `stream_entry` — second `match` arm `fields => (&parts[0], fields)` treats an entry without a nested field array as a flat field list; undocumented shape no Redis version sends. Harmless fallback, slightly speculative.
- src/kv/reply.rs:~78 `map_set` — a RESP3 map under `XRANGE`/`XREVRANGE` would never be reached (XRANGE replies are arrays), so the `has_arg("WITHSCORES")` branch there is the only cross-command logic; fine, but untested (no map + WITHSCORES test).

No over-engineering: no traits/generics, small helpers only. No scope creep.

VERDICT: accept
KANBAN-DONE Q-20
