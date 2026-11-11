# R-15 review: architecture (round 1)

Checked: `git diff build...HEAD` (3 files), `.kanban/architecture.md` lines 1103-1108, `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` (all clean).

Conformance:
- `src/es/reply.rs` `shape(_req: &EsRequest, body: &Value) -> Vec<ResultSet>` matches the fixed signature exactly.
- `es/mod.rs` adds only `pub mod reply;`. `sort.rs` is the only other file touched. No `Cargo.toml`, `lib.rs` or other module changes.
- `value_kind` maps exactly the ES types the architecture lists (long integer short byte double half_float scaled_float unsigned_long, keyword text wildcard constant_keyword match_only_text, date_nanos, boolean). It is tested.
- Pure function: no threads, channels or I/O, so the threading rules are untouched.

Findings (minor, none blocking):
- src/es/reply.rs:130 — `aggregation_set` returns `Option<ResultSet>` but every path is `Some`; the `filter_map` at :37 is then a plain `map` — needless indirection; return `ResultSet`.
- src/es/reply.rs:72-79 — per hit, each column does a linear `find` over the hit's leaves, and `record` (:120) does a linear `position` over the column names — O(columns²) per hit, which adds up for wide `_source` and large result pages. Not wrong; a `HashMap` index would remove it if it shows up in practice.
- src/es/reply.rs:16 — a `null` body yields zero sets rather than the "anything else → path,value" set; the worker (R-16) must handle an empty `Vec`. Confirm that is the intended contract.

VERDICT: accept

KANBAN-DONE R-15
