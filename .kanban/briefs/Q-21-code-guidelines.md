# Review brief Q-21 — facet: code-guidelines

You review ONE facet of card Q-21. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want Redis commands to run on their own thread with the same events as SQL, so that the window never blocks and results land in the tab.

## Scope

- new `src/kv/protocol.rs`, `src/kv/worker.rs`; `src/db/protocol.rs`: `Event::KeysScanned`, `Event::ScanFailed`
- new `tests/live_redis.rs`

## Out of scope

- UI (Q-22, Q-23)

## Acceptance criteria

- [ ] `KvConfig::from_conn`: database empty → 0, a number 0–15 → that db, else Err; `url()` is `redis://` or `rediss://` (tls) with user and password percent-encoded, `#insecure` when insecure; `Debug` never prints the password (tested)
- [ ] Connect → `Connected { server: "Redis <version>" }` (from `INFO server`) and `ContextChanged(DbKey { server_name: "redis://host:port", database: "<db>" })`; failure → `ConnectFailed`
- [ ] Execute runs each non-empty line: parse error or read-only refusal → `QueryFailed` and the rest is skipped; else `ResultStarted`/`Rows` (shaped) per line and one `QueryDone` with the total rows; a server error reply → `QueryFailed` with its text
- [ ] `allow_write: true` skips the read-only check for that one Execute; `SELECT n` updates the context
- [ ] Scan: `SCAN` with `MATCH <escaped prefix>*` and `COUNT 1000` until 10 000 keys or cursor 0, `TYPE` per key pipelined, → `KeysScanned { keys sorted, complete: cursor reached 0 }`; failure → `ScanFailed`
- [ ] the cancel flag is checked between lines; read timeout 30 s on the connection
- [ ] live tests (16379): connect, GET/HGETALL shaped, read-only refuses SET and the key is unchanged, override allows one SET, scan of a prefix with 3 keys returns them with types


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

# Q-21 review — code-guidelines (r1)

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. No `#[allow]`, no dead code found.

Findings (all minor, none blocking):

- src/kv/worker.rs:58-64,72 — `run`/`handle` thread a `connect_timeout` parameter, but `spawn` is the only caller and always passes `CONNECT_TIMEOUT`; no test varies it. Needless indirection; use the const in `connect`.
- src/kv/protocol.rs:90-94 — `url()` clones `self.host` just to build the string; `Cow`/direct `write!` branches avoid the allocation. Cold path, taste only.
- src/kv/worker.rs:298-300 — after a `SELECT` that succeeded and a later line that fails, `report_context` is not called, so the UI's context stays on the old db although the session moved. Not a style issue; consider calling `report_context` on the failure path too (functional, flagged for the behaviour reviewers).

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
