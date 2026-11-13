# Review brief Y-10 — facet: test-coverage

You review ONE facet of card Y-10. You do not fix anything; you do not commit.

## The card
## Story

As a user whose connection gets no answer, I want to be told it timed out and what to check, so that I can fix the profile.

## Scope

- timeout errors mapped to a readable message with host, port, seconds
- Redis: TLS hint with the profile's TLS flag
- same mapping for SQL and ES timeouts

## Out of scope

- changing timeouts
- auto-detecting TLS

## Acceptance criteria

- [ ] test: a Redis server that accepts TCP and never answers (local listener) gives the No answer message naming host, port and TLS off, not 'os error'
- [ ] test: Test connection and opening the connection show the same text for that server
- [ ] test: a refused login still shows the server's error text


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

# Y-10 review — test-coverage (r2)

New since r1: commit b1f2ba2 (SQL). `src/kv/worker.rs` and `src/es/worker.rs` are unchanged vs r1.

## r1 findings
- SQL mapping missing — FIXED in code (`no_answer_text`, `src/db/worker.rs`); existing `a_silent_server_times_out_the_connect` now asserts the exact text with host, port and seconds. Passes. Fine. (Minor: "within 0 s" pins sub-second truncation; harmless.)
- Redis TLS "on" branch untested — NOT fixed (`src/kv/worker.rs`, only `tls: false` asserted). A bug hardcoding "off" stays green.
- ES timeout mapping untested — NOT fixed (`src/es/worker.rs:537`, no test touches it). Scope names ES; a regression to raw ureq text goes unnoticed.
- Redis connect-timeout path / PING branch untested — not fixed; low value, not blocking.

## New defects from the fix
None.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
