# Review brief F-15 — facet: test-coverage

You review ONE facet of card F-15. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want logical reads and CPU per table after a run, so that tuning shows its effect.

## Scope

- editor toggle `IO/Time`: sends `SET STATISTICS IO, TIME ON` with the run; info messages parsed into a per-statement table with totals

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a two-table join shows two rows plus totals (parser tested on English messages)
- [ ] raw messages stay available; non-English messages fall back to raw text
- [ ] toggle off sends no `SET`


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

# F-15 review — test-coverage (r2)

`cargo test -q`: green (1338 passed). Status of r1 findings:

1. FIXED — the `Kind::Mssql` guard moved out; run.rs now sends the flag, the toggle test covers off/on/off with the script untouched. Non-MSSQL kinds ignore the flag (Kv backend), so no new defect.
2. FIXED — English case asserts `messages == [ENGLISH]`.
3. PARTLY — unknown `query_id` is covered (`messages_of_another_query_are_dropped`). Still untested: a Messages event for a query on a NON-active tab must not switch `app.tab` (`on_screen` in src/ui/app/messages.rs:17). Dropping that check passes all tests and hijacks the user's tab.
4. FIXED — `a_new_run_clears_the_messages`.
5. FIXED — "no messages: no tab" asserted; present case is reached through the tab selection test.
6. FIXED — sum of several time blocks, missing counters, `#tmp`, counterless table line.
7. NOT FIXED, minor — English table line + German time line (partial parse) not covered. Not blocking.
8. PARTLY — worker now has a live test (`tests/live.rs`, ignored) for Messages emitted on a statistics run and none on a plain run. Still untested: `Collected::push_message` byte cap (src/db/worker.rs, `MESSAGES_LIMIT`, `<=` boundary): pure, one unit test (drop a message that would pass the limit, keep a later smaller one or not — pin the behaviour). A flipped `<=`/`>` or a missing `bytes +=` passes today.
9. OK — gate.rs assertion change is needed because the test app has an MSSQL link by default (IO/Time checkbox draws); the override assertion still covers its purpose. No defect.
10. MOOT — `with_statistics` removed; script asserted unchanged incl. `-- x`.

Open (rework): #3 non-active-tab case, #8 `push_message` cap unit test.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
