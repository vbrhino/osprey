# F-04 review — code-guidelines, round 1

fmt, clippy `-D warnings`, `cargo test -q`: clean.

- src/kv/reply.rs:~262 `write_utc` — hand-rolled civil-from-days (magic 719_468/146_097…) while `chrono` is already a dependency (`ui/history.rs:203` uses `DateTime::from_timestamp_millis`). Use `chrono::DateTime::from_timestamp(seconds, 0)` + `format("%Y-%m-%d %H:%M:%S")` inside the cell closure; deletes ~20 lines of error-prone date math. Its `-> bool` is always `true` (dead return); an out-of-range stamp should give NULL, which chrono's `Option` gives for free.
- src/kv/reply.rs slowlog `client` closure — two `String::new()` allocations per row, then a copy via `push_str`. Write straight into `out` (`write_value(out, addr)`, then the name into a reused/borrowed buffer or only when non-empty); per-row allocation on a 128-row hot-ish path is needless.
- src/kv/reply.rs slowlog `parts` — `match … { Value::Array(parts) => parts, _ => &[] }` and `seconds` match: use `let Value::Array(parts) = entry else { &[] }`-style or `if let`; minor.
- src/kv/reply.rs:15-18 and src/engine/mod.rs:112 — doc comments not wrapped (>100 cols; rustfmt does not reflow comments). Rewrap.
- src/kv/worker.rs:438 and src/engine/mod.rs `check_kv_script` — `#`-comment skipping duplicated in two places; a comment predicate shared with `parse_line` would keep gate and executor from drifting.

VERDICT: rework

KANBAN-DONE F-04
