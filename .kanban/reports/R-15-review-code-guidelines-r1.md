# R-15 review: code-guidelines (r1)

fmt, clippy `-D warnings`, tests: all green.

Findings (minor, none blocking):
- src/es/reply.rs:12 — `shape(_req: &EsRequest, ..)` has an unused parameter silenced with `_` — dead API surface; fine only if the next card (sending) needs `req`, otherwise drop it.
- src/es/reply.rs:79-86 — per hit, per column, linear `leaves.iter().find(..)` is O(columns × leaves) string compares per hit — wide `_source` x many hits is quadratic; index leaves by name (e.g. `HashMap<&str, &Value>`) or keep a column→position map.
- src/es/reply.rs:120 — `record` does a linear `names.iter().position(..)` per leaf — same quadratic pattern on first pass; an `IndexMap`/`HashMap<String, usize>` fixes both.
- src/es/reply.rs:92-103 — `flatten` allocates a `String` per node (`format!`/`key.clone()`) and `to_owned` per leaf; acceptable, but the second pass in `hits_set` repeats the whole flatten per hit; could cache leaves from pass one.
- src/es/reply.rs:241,338,350 — `let _ = ..` discards `push_cell`/`write!` results without a comment on why it is infallible — add one line or `debug_assert!`.
- src/es/reply.rs:255,161 — non-object items of a top-level array are silently dropped (`as_object().into_iter().flatten()`); intentional per card, but undocumented in `object_rows`' doc comment.

VERDICT: accept
KANBAN-DONE R-15
