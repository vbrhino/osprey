# Review brief Q-21 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Q-21 review — architecture (r2)

Checked `git diff build...HEAD` again, with the r1→r2 delta at `9980a69..dfdea11`. The delta touches only `src/kv/protocol.rs`, `src/kv/worker.rs` and `tests/live_redis.rs`, all in scope. `cargo fmt --check`, `clippy -D warnings` and `cargo test` pass.

r1 findings:
- A failed or cancelled query now reports its context too: `QueryFailed`, then `report_context` (`src/kv/worker.rs:293-304`). This matches `db::worker`. The live test is `SELECT 1\nNOSUCHCMD` (`tests/live_redis.rs:520`). Fixed.
- The `connect_timeout` plumbing is gone and `connect` uses `CONNECT_TIMEOUT` directly. Fixed.

New in the delta: if the server answers `INFO server` with an error (no auth, wrong password, not allowed), the connect fails with `ConnectFailed`. Before, the UI got `Connected` for a session it could not use. This is correct and fits the protocol.

## Findings

None.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
