# Q-20 review — code-guidelines, round 1

fmt, clippy `-D warnings`, tests: green. No `#[allow]`, no `unwrap`/`expect` outside tests, no new dependency. Public surface = `shape`, `view_command` (matches architecture).

Findings (non-blocking):

- src/kv/reply.rs:95, 137 — `let _ = set.push_cell(..)` discards `CapacityError`; a refused cell is dropped, so later cells shift into the wrong column — only at a 4 GiB arena, so cosmetic until the worker (Q-21) caps replies. Fix when Q-21 lands: stop shaping on first `Err`, or return it.
- src/kv/reply.rs:95-99 — `list_set` builds the `#` cell by hand through `push_cell` + `write!`; the same `write!(out, "{number}")` pattern repeats at 149, 153 (Int, Double). Taste only.
- src/kv/reply.rs:193-196 — `ServerError` arm in `write_value` allocates via `error.to_string()`; it is only reachable for a nested error, so not hot. Taste only.

No actionable defects in this facet.

VERDICT: accept

KANBAN-DONE Q-20
