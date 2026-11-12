# Review brief A-13 — facet: test-coverage

You review ONE facet of card A-13. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want PRINT output and row counts, so that I see what a script did.

## Scope

- worker collects info messages and per-statement row counts per query; a Messages tab next to the results
- all errors of a batch, not only the first

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: `PRINT 'hello'; SELECT 1` shows `hello` in Messages
- [ ] live: an UPDATE under the override shows `n rows affected`
- [ ] two errors in one batch both show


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

# A-13 review r1 — test-coverage

`cargo test -q` passes (live tests are `#[ignore]`, not run here).

Findings:

- src/ui/tabs.rs:374 — `messages.clear()` on a new run has no test. If it regresses, the Messages of the previous run stay and mix with the new run's. Add a test: fill messages, start a new run in the tab, assert empty. Same shape as the existing `sets`/`plans` clear.
- src/ui/app/events.rs:288-293 — the `QueryFailed` fallback has only its dedupe half tested (error already filed by `BatchError`). The branch "driver error without a preceding `BatchError`" (a connection loss, say) is untested. Deleting the fallback would leave every test green and a failed query would show an empty Messages tab. Add a test: `QueryFailed` alone leaves `[Error(msg)]`.
- src/ui/app/events.rs:183-194 / `note` — stale or foreign events are not covered. The test checks the wrong tab on screen, but not an event whose `query_id` is not running (an old query, after cancel or rerun), nor one for another profile. A `note` that ignores `running()` would still pass. Add one case: an `Info` with a stale `query_id` is dropped.
- src/ui/app/view.rs:243 (`result_slots`) — the pure slot builder has no test for the Messages slot: shown when `messages` is non-empty, absent otherwise, and ordered after Plan and before Details. The AC "shows `hello` in Messages" depends on this gate; a flipped condition would hide the tab and no test fails (live tests assert events only, not the UI).
- tests/live.rs:1201-1266 — the live tests assert worker events only, not that the UI receives them. That is acceptable given the unit test, but nothing links the two. The "rows affected" text (`format!("{rows} rows affected")`, view.rs `show_messages`) is untested, and not unit-testable without extracting a pure formatter. Optional: extract `fn message_text(&TabMessage) -> String` and test it ("1 rows affected" wording included).
- tests/live.rs:1259 (`every_error_of_a_batch_reaches_the_ui`) — asserts `errors.len() == 2` over `messages_of`, which also counts Info/rows events. Safe for this SQL, but it would not catch a worker that emits the first error twice and drops the second, since only `[0]` and `[1]` contents are checked. Low risk; ok.

The first three can break behaviour silently, so they are the real gaps. The slot test is the fourth.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
