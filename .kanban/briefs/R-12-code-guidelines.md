# Review brief R-12 — facet: code-guidelines

You review ONE facet of card R-12. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a command my connection cannot run to fail visibly, so that a tab never hangs on Running.

## Scope

- `src/ui/link.rs`: `Backend::{kind, events, cancel_flag, connect, execute, disconnect, shutdown}`, `Unsupported`
- `src/ui/app/connection.rs`, `src/ui/app/run.rs`, `src/ui/app.rs` (`on_exit`): use the verbs; `misrouted` deleted

## Out of scope

- the Elastic variant (R-18)

## Acceptance criteria

- [ ] `open_connection`, `send_run`, `disconnect_link` and `on_exit` contain no `match` on `Backend`/`Kind`
- [ ] `Backend::connect(cfg)` builds the engine's config; for Redis a bad database index becomes the engine's `ConnectFailed` (as today, tested)
- [ ] every former `misrouted(..)` call site fails the tab (or the request) with `Unsupported("<what> is not available on <Kind::display>")` shown in the tab status; tested for Explain on a Redis tab
- [ ] `grep -rn misrouted src` is empty; all other tests unchanged


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# R-12 review — code-guidelines, round 1

fmt, clippy `-D warnings`, tests: green. `grep -rn misrouted src`: empty.

Findings:

- src/ui/link.rs:~64 (`Backend::connect`) — a failed `send` of `Connect` is discarded (`let _ =`) and the method returns `Ok(())`. The old path (`send_to`/`send_kv`) ran `thread_stopped` on a closed channel; now a stopped thread at connect leaves the session on Connecting with no visible failure. Same class of defect the card exists to remove. Return the send failure (or a bool/Result like `execute`) and fail the link in `open_connection`.
- src/ui/app/connection.rs:~173 / `connect_failed` — a bad Redis index now calls `open_link` (spawns a worker thread) then `close_link` drops it. Previously the config was validated before any thread started. Wasted thread + channel per refused click; the test assertion "a profile that cannot connect gets no thread" was weakened to match. Prefer validating before spawn (e.g. `Backend` constructor/`prepare` step) or at least note it.
- src/ui/app/connection.rs:~314 (`fail_unsupported`) — `let Unsupported(message) = Unsupported(format!(..));` wraps and immediately unwraps; dead ceremony. Use `let message = format!(..)`. Then `Unsupported` is only produced by `Backend::connect`, where its doc ("is not available on <engine>") does not match its content (a config error text). Fix the doc or rename.
- src/ui/link.rs `Backend::connect(&self, cfg: &ConnConfig)` — the Sql arm does `cfg.clone()`, while `open_connection` owns `cfg` and never uses it afterwards. Take `ConnConfig` by value; drops a clone of a struct with strings.
- src/ui/app/tests/redis.rs:~489 — `drop(workers.last());` drops an `Option<&_>`; no-op. Remove it.
- src/ui/link.rs `Backend::execute` — returns `bool` ("false when the thread has stopped"); `Result<(), Stopped>` or at least a consistent shape with `connect` would read better. Taste only.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
