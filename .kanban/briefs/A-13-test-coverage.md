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

# A-13 review r2 — test-coverage

`cargo test -q` passes (1360 unit tests, 0 failed).

r1 findings:

- `messages.clear()` on a new run — fixed. `src/ui/tabs.rs` start test now pushes a message and asserts it is gone.
- `QueryFailed` fallback — fixed. `a_failure_without_a_batch_error_is_listed_in_messages` asserts `[Error("connection reset")]`.
- Stale event — fixed. `a_message_of_a_replaced_query_is_dropped` sends `Info` with a non-running `query_id` and asserts the tab stays empty.
- Messages slot gate — fixed. `the_messages_slot_shows_only_with_messages` checks absent and present via `result_slots`, which is now `pub(super)`.
- Rows-affected formatter, live error count — optional in r1, not raised again.

No new defect from the fixes.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
