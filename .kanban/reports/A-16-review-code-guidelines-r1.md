# A-16 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: clean. No `#[allow]` added.

Findings (all minor):
- src/es/worker.rs:~312 — `counted.get(&name).cloned()` clones a String per index; `counted` is never reused. Make it `mut` and use `remove(&name)`.
- src/es/worker.rs:~575 `encode_non_ascii` — `out.push_str(&format!(..))` allocates per non-ASCII byte; use `write!(out, "%{byte:02X}")` (`std::fmt::Write`).
- src/es/console.rs:~135 — `serde_json::to_string(..).unwrap_or_default()` silently swallows an error and would emit an empty literal (invalid JSON). Infallible for `&str`; use `.expect(..)` or format-free escaping so a failure is not hidden.
- tests/live_es.rs:77 `segment()` duplicates `encode_non_ascii` logic (with a per-byte `String` alloc). Test-only; acceptable, but could share.

VERDICT: accept
KANBAN-DONE A-16
