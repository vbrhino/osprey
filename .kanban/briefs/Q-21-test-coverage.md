# Review brief Q-21 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# Q-21 review — test-coverage — round 3

Checks: fmt, clippy `-D warnings`, `cargo test -q` green (796 unit). Live on 16379 with env: 15/15 green. Without env: 15/15 fail (expected).

## Round-2 findings

| # | Status |
|---|---|
| #10 live suite green with nothing tested | fixed: `live_server` `expect`s port and password |
| A `NOPERM` on `INFO` refused the connect | fixed (worker.rs `refused_login`) + `an_account_that_may_not_run_info_still_connects` |

## Findings

- **src/kv/worker.rs `server_version` / `refused_login` — the `NOAUTH` arm has no test. That arm is exactly the round-1 #2 bug.** With a password in the URL, redis-rs sends `AUTH` during the handshake, so `a_wrong_password_ends_the_connect` fails in `get_connection_with_timeout`, before `INFO`. With no password against a server that needs one, `INFO` gets `NOAUTH`, and only `refused_login` stops it becoming `Connected { server: "Redis" }`, which is what I saw in round 1. Change `refused_login` to return `false` and all 15 live tests still pass. Add a live test: `KvConfig { password: String::new(), ..live_server() }` → `ConnectFailed` whose message contains `NOAUTH`.
- tests/live_redis.rs:58 — the doc comment still says "None when no server was named"; `connected` no longer returns an `Option`. Trivial; fix with the test above.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
