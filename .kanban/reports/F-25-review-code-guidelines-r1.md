# F-25 review — code-guidelines, round 1

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are clean. No `#[allow]`, no dead code.

Findings (minor, none blocking):
- src/kv/worker.rs:630 — `std::collections::HashSet` spelled inline; every other import of the file sits at the top — move it to a `use`.
- src/kv/worker.rs:636 — `seen.insert(key.clone())` allocates a second `String` per scanned key on the hot path; dedupe only the keys kept (e.g. `HashSet<&str>` is not possible while pushing, so drop `seen` for the `keys.truncate` path or accept and note why SCAN duplicates matter).
- src/kv/worker.rs:677-679 — `kind.clone()`, `bytes.clone()`, `ttl.clone()` of `Value` per key; `replies` could be consumed (`into_iter`/`from_owned_redis_value`) to move instead of clone.
- src/kv/memory.rs:160,170 — `group` builds a `String` key per sampled key (`usage.kind.clone()`, `format!("{head}:")`) before grouping; group by `&str`/borrowed key and allocate only for the rows emitted.

VERDICT: accept
KANBAN-DONE F-25
