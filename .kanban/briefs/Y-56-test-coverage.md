# Review brief Y-56 — facet: test-coverage

You review ONE facet of card Y-56. You do not fix anything; you do not commit.

## The card
## Story

As a user who disconnects during a slow count, I want the count's thread and connection gone too, so that nothing keeps talking to the server after I closed the link.

## Scope

- `db::count::spawn` takes a cancel flag (as the query cancel does); closing the link sets it
- the count's own connection is closed when cancelled; the thread ends within a second

## Out of scope

- the count's SQL

## Acceptance criteria

- [ ] live (14330): a count over a slow query (`WAITFOR DELAY '00:00:05'` in a test view or a CTE) cancelled by closing the link leaves no extra thread after 1 s and no session left on the server (`sys.dm_exec_sessions` for the app's program name)
- [ ] test: a count answer arriving after the link closed is dropped, not shown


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

# Y-56 review — test-coverage, round 1

Scope: `git diff build...HEAD`. I read the diff and the surrounding code. I did not run the suite.

## Findings

1. `src/ui/app/tests/paused.rs:~194` (`closing_the_link_cancels_its_count_and_drops_its_late_answer`): the "late answer is dropped" half passes whether or not any drop logic exists.
   - `close_link` removes the link, and `show_results` and `paused_rows` need a link, so the bar is gone either way.
   - The card's second criterion (a count answer arriving after the link closed is dropped, not shown) is therefore only vacuously covered.
   - `close_link` leaves `self.paused[profile_id]` in place, and the test never inspects it.
   - After the late `Ok(150_000)`, the stale entry may become `Count::Known(150_000)` on the next `poll_count`. If the same profile reconnects and pauses, the bar could show that old total.
   - Fix: assert on `app.paused` (no `Known` total for the profile after the drain), or reconnect the profile and assert the bar does not show 150 000. Alternatively, make `close_link` clear `paused` and assert that.
   - The first half (the flag is raised) is a real assertion.

2. `src/db/count.rs` (`cancellable` and `count`): there is no unit test for `cancellable`.
   - The sibling `db/worker.rs` has `a_set_cancel_flag_ends_a_wait_on_work_that_never_finishes` and `a_wait_ends_on_the_flag_and_otherwise_returns_the_answer`. This copy has none.
   - Bugs these would catch:
     - an inverted flag check (cancel when unset), which breaks every count;
     - a flag that is ignored, so a hung server never ends;
     - a restarted future instead of a re-polled one.
   - The live test covers only a set flag during a slow read, and it needs a server (`#[ignore]`). The default `cargo test` run has no coverage of this path.
   - Fix: add two unit tests with `pending()` and `ready()` futures, modelled on the worker tests. They need no server.

3. `src/db/count.rs`: the cancel path during connect (`Some(...)` / `None` on the `connect` call, returning `CANCELLED`) has no test.
   - A cancel that lands while the connection is being opened is the other branch that must drop the half-open connection.
   - The live test cancels only after `sessions_of(..., 1)`, so the session already exists and the connect phase is never cancelled.
   - Fix: a unit test of `count`/`cancellable` with a pending connect future and a set flag. Or a live test that sets the flag immediately after `spawn` and expects 0 sessions and the `CANCELLED` answer.

4. `tests/live.rs:~1710` (`closing_the_link_ends_a_running_count_and_its_session`): the "no extra thread" criterion is proxied by `notify`.
   - `notify` fires before the closure returns, so "the thread is gone" is inferred, not observed. The 0-session check does cover the connection.
   - Acceptable. Optional hardening: keep the `JoinHandle`, or compare the process thread count.
   - Not a defect.

5. Flag sharing with query cancel is untested.
   - The count shares the link's query cancel flag.
   - `stop_paused` and `run_on` set it, so Stop on a paused run also cancels the count. This is probably fine.
   - `execute` clears the flag at the start of every query. A count still running when the user starts a new query on the same link would then lose its cancel signal until `close_link` sets it again.
   - Neither interaction has a test. If the coupling is intended, one test should pin it.
   - Minor.

## Check

- Live criterion (slow count, cancel, thread gone within 1 s, 0 sessions): covered, with the 1 s bound, the `CANCELLED` answer, and a session count taken before and after through `dm_exec_sessions` for a dedicated login.
- The existing live test was updated to the new signature and still asserts a count of 50 000 on its own connection.

VERDICT: rework

Reason: finding 1 means the acceptance criterion "a count answer arriving after the link closed is dropped, not shown" has no test that would fail if the behaviour broke. Finding 2 is a cheap server-free gap in the same facet.


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
