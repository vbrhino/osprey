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

# Q-21 review — test-coverage — round 2

Checks: fmt, clippy `-D warnings`, `cargo test -q` green (796 unit). Live on 16379 with password: 14/14 green.

## Round-1 findings

| # | Status |
|---|---|
| 1 SELECT then failure → context | fixed (worker.rs:295-304) + `a_failing_line_after_a_select_still_reports_the_database` |
| 2 wrong password → ConnectFailed | fixed + `a_wrong_password_ends_the_connect` — but see new finding A |
| 3 parse error skips rest | fixed (live_redis.rs:353) |
| 4 refusal / server error skips rest | fixed (:384, :419) |
| 5 ResultStarted, set_index, total_rows | fixed via `outline` (:331-344) |
| 6 blank lines mid-script | fixed (:334) |
| 7 cancel between lines, scan cancel | fixed (:541, :588) |
| 8 MATCH / escaping | fixed (sibling key :645, glob prefix :682); private-helper test dropped |
| 9 `complete: false` at limit | fixed (:713) |
| 10 live suite green with nothing tested | **not fixed** |
| 11 version / non-zero db | fixed (version compared with an independent `INFO`, db 2) |

## Findings

- **tests/live_redis.rs:40-43 — round-1 #10 still open.** With no env, `cargo test --test live_redis -- --ignored` reports `14 passed … finished in 0.00s` (checked). Unset `REDIS_TEST_PORT` still skips silently. Only a missing password panics, and only when a port is set. `tests/live.rs` panics on missing env. Do the same: `expect` on `REDIS_TEST_PORT`, as on the password.

- **A (new, from fix 2) — src/kv/worker.rs:199-208 — any error reply to `INFO` now fails the connect, NOPERM included.** `INFO` is in ACL categories `@slow @dangerous`, not `@read`. An ACL user limited to `+@read` is the natural account for a read-only profile, and it gets `NOPERM` and cannot connect at all, although every read command would work. Fail only on auth errors (`NOAUTH`/`WRONGPASS`, i.e. `ErrorKind::AuthenticationFailed` or those codes). Keep `NOPERM` as "Redis" without a version. Test: a live test that makes `ACL SETUSER mssql-ui-test-reader on >pw ~* -@all +@read` and connects as it → `Connected { server: "Redis" }`, then deletes the user. The wrong-password test stays as is.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
