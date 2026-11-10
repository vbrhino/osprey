# P-05 review — code-guidelines (r1)

Scope: `git diff build...HEAD` (`src/db/worker.rs`, `tests/live.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` green (276 unit passed, live ignored).

## Findings

- `src/db/worker.rs:543-559` — `execute` drops the `bool` of both final `send(..)` calls and returns `Ended::Reported` regardless; before this card that `false` ended the DB thread. Now a UI that dropped its receiver still gets a context query run against the server (`report_context`, line 213), and the "false means the UI dropped its receiver" contract every other path keeps is silently broken (the one other discarded `send`, line 99, is marked `// Deliberate:`). The two arms are also near-duplicates. Fix: build the event in the `match`, then `if send(events, notify, event) { Ended::Reported } else { Ended::Gone }`.
- `src/db/worker.rs:4` — `use std::future::Future;` is redundant: `Future` is in the Rust 2024 prelude (`edition = "2024"`). Dead import.
- `src/db/worker.rs:316-326` — the `else` branch of `connection.take()` is unreachable: the only caller reaches it right after `connection.as_mut()` returned `Some` (line 192). It duplicates the `QueryFailed("cancelled")` send below. Take the `Connection` by value in the caller (`connection.take()` at line 215, pass the owned struct) and the branch, the duplicated `CANCELLED.to_owned()` (lines 323, 343) and the dead path go away.
- `src/db/worker.rs:335` — `Ok(Err(_)) | Err(_) => None` spells out the catch-all; `timeout(..).await.ok().and_then(Result::ok).map(|(client, _)| Connection { .. })` or `_ => None` says the same. Taste; no rework on its own.

VERDICT: rework
KANBAN-DONE P-05
