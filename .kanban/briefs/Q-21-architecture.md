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

# Q-21 review — architecture (r1)

Scope checked: `git diff build...HEAD` (9980a69). Files: `src/kv/protocol.rs`, `src/kv/worker.rs`, `src/kv/mod.rs` (+2 `pub mod`, as architecture.md:211), `src/db/protocol.rs` (+`KeysScanned`, `ScanFailed`), `tests/live_redis.rs`, `src/ui/session.rs` (two arms added to an exhaustive match: forced by the new variants, accepted). No `Cargo.toml`/`lib.rs` change. Public signatures match architecture.md:931-943. Threads: own `std::thread`, `std::sync::mpsc`, only shared state is the `cancel` flag. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green.

## Findings

- `src/kv/worker.rs:298-299` — a failed or cancelled query returns `QueryFailed` without `report_context`. Script `SELECT 3` + `BADCMD` (or `SELECT 3` + a read-only refusal, or a cancel after the `SELECT`) leaves the session in db 3 while the UI still holds `DbKey { database: "0" }`: the next query, the key tree scan and history/favorites run against a database other than the one shown. `db::worker::query` reports context for every `Ended::Reported`, failed queries included (`src/db/worker.rs:371-374`); the Redis twin should match. Fix: send `QueryFailed`, then `report_context(open, uplink)`. Add a live test: `SELECT 1\nNOSUCHCMD` → `QueryFailed` then `ContextChanged(database: "1")`.
- `src/kv/worker.rs:49,63,114` — `connect_timeout` is threaded through `run` and `handle`, but `spawn` always passes `CONNECT_TIMEOUT` and no test calls `run` directly. Use the constant in `connect`. In `db::worker` the parameter exists because the reconnect-after-cancel needs it; here nothing does.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
