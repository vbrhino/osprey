# P-05 review — code-guidelines (r2)

Scope: r1 findings against `git diff aea47fa..HEAD` (commit 2a6cea7). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` green (276 unit passed, 29 live ignored).

## r1 findings

- `worker.rs` end of `execute` (now 549-561) — fixed: the event is built in one `match`, `send`'s result maps to `Ended::Reported` / `Ended::Gone`.
- `worker.rs:4` redundant `use std::future::Future` — fixed: removed.
- `reconnect_after_cancel` unreachable `else` — fixed: the caller now `take()`s the connection and passes it by value (`dropped: Connection`); the dead branch and the second `CANCELLED.to_owned()` are gone (one use left, line 346).
- `Ok(Err(_)) | Err(_)` — fixed: `.ok().and_then(Result::ok).map(..)`.

## New defects from the fix

None. Every `Execute` path that keeps the taken connection puts it back (refused by the gate, `Ended::Reported`); `Ended::Cancelled` hands it to the reconnect; `Ended::Gone` ends the thread, so leaving the slot empty is harmless.

VERDICT: accept
KANBAN-DONE P-05
