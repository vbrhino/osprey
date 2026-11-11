# Review brief A-03 — facet: test-coverage

You review ONE facet of card A-03. You do not fix anything; you do not commit.

## The card
## Story

As a user whose VPN dropped or whose server restarted, I want the next run to reconnect by itself, so that I do not disconnect and connect by hand.

## Scope

- SQL and Redis workers: an IO/protocol error marks the connection dead; the next command reconnects once with the same config and restores `USE <db>` / `SELECT <n>`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live with a killable local proxy: after the proxy dies and comes back, the next SQL run succeeds and the status said `reconnecting`
- [ ] same for Redis
- [ ] a reconnect that fails emits `Disconnected` with the reason; the tree reloads after a reconnect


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

# A-03 review — test-coverage — round 1

Scope: `git diff build...HEAD`. `cargo test -q` green (lib 1048 passed); live suites not rerun here.

Covered: AC1 (`tests/live.rs` reopen in tempdb), AC2 (`tests/live_redis.rs` reopen in db 3), AC3 failed reopen for SQL (`break_and_expect_lost`) and Redis, and the SQL tree reload (`src/ui/app/tests/tree.rs:7`). The explorer → `checked` → `Lost` path is covered too.

## Findings

- `src/db/worker.rs:513`, `src/kv/worker.rs:344`: no test for `Health` on a lost or dying connection.
  - Neither `Health` on `Slot::Lost` (answers `the connection was lost`, does not reopen) nor a health poll that finds the socket dead and marks it `Lost` has a test.
  - That is the main VPN-drop case: the user is idle and the poll finds the loss first.
  - Two plausible bugs go uncaught:
    - adding `Health` to `reopens` makes polls reconnect, or `Disconnect` the link while the network is down;
    - a poll that does not mark the slot `Lost` leaves a dead client that fails every later run.
  - Add one live test per worker: kill the proxy, poll `Health` (expect a lost failure and no `Connected`), poll again (expect `the connection was lost`, still no `Connected`), revive, run, expect `Connected` … `QueryDone`.
- `src/kv/worker.rs:316`: no test for a Redis `Scan` that hits a dead socket (`Failure::of` → `slot.lose()`), or for a `Scan` that reopens.
  - The SQL explorer has this test; the Redis key tree does not.
  - If `failure.lost` were ignored in the `Scan` arm, the dead socket would stay in the slot, and no test fails.
- `src/db/worker.rs:523`, `src/kv/worker.rs:361`: no test that `Disconnect` on a `Lost` slot closes it for good.
  - Plausible bug: a change that keeps `Lost` across `Disconnect`, or an early `revive` in that arm, silently reconnects a link the user closed.
  - Test: kill, run (lost), `Disconnect`, revive, run → `not connected` with no `Connected`.
- `src/db/worker.rs:444`: no test for the `UseDatabase` loss path. A `USE` on a dead socket should mark the slot `Lost` and fail with `…reconnecting on the next run`.
  - It has its own `loses_connection` branch, separate from `query`.
  - If that branch fell back to `Slot::Open`, the dead client would stay, and no test catches it.
- `src/ui/app/tests/tree.rs:7`: AC3's "tree reloads after a reconnect" is tested for SQL only.
  - No test checks that a `Connected` on a Redis link resets the key tree (`link.keys.reset()`), during a run or otherwise.
  - Dropping that reset would leave the Redis key tree showing the keys of the dropped session.
- `tests/live.rs:2210`, `tests/live.rs:2243`, `tests/live_redis.rs:938`: these assertions use `contains("reconnecting")`, which `reconnecting failed: …` also satisfies.
  - The loss message is fixed (`the connection was lost, reconnecting on the next run`), so assert `ends_with` that, as `break_and_expect_lost` does.
  - Otherwise a worker that tries to reopen inside the failing run, which the card forbids ("never replayed"), would still pass the first assertion.
- `src/kv/worker.rs:231` (minor): the fallback has no test. When the reopened server refuses `SELECT <n>`, the worker lands in the profile's db and the UI is told that db. This is low risk; a unit or live test with an out-of-range index would cover it.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
