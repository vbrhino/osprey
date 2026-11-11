# Review brief A-11 — facet: test-coverage

You review ONE facet of card A-11. You do not fix anything; you do not commit.

## The card
## Story

As a user who typed `SET ROWCOUNT 2`, I want the object tree and completion to stay complete, so that a session setting does not hide databases.

## Scope

- metadata queries (explorer, catalog, completion, health) reset `ROWCOUNT 0`, `SHOWPLAN_* OFF`, `TEXTSIZE -1` first, or run on a second connection
- a non-default ROWCOUNT or SHOWPLAN shows a chip in the status bar

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] live: after `SET ROWCOUNT 2` the explorer lists every database
- [ ] live: after `SET SHOWPLAN_XML ON` the explorer still lists, and the chip shows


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

# A-11 review — test-coverage (r1)

Checked: `git diff build...HEAD`. Unit test `the_chip_follows_the_last_set_of_each_option` and the two live tests read well; the criteria's happy paths are covered. Gaps:

- src/ui/link.rs:~290 (tests) — `SessionSet::apply` edge cases untested: `SHOWPLAN_ALL` / `SHOWPLAN_TEXT`, `SET ROWCOUNT 0` mixed with other statements in one batch, tokenize error leaves state unchanged, `SET ROWCOUNT @n` (variable, no Number token → chip stays stale), `SET` inside a comment or string. Any of these can show a chip that lies; the one test covers only the straight path.
- src/ui/app/run.rs:334 — the wiring `link.session_set.apply(&sql)` on run has no test. Deleting the call fails nothing, so the chip would never show and no test would notice. Needs an app-level test (run `SET ROWCOUNT 2` → `active_link().session_set.chip()` is `Some`), in the style of src/ui/app/tests.
- src/ui/app/view.rs:712 — chip drawing is `show*`-exempt, but nothing pins that the chip is per active link (second link without SET shows none); covered only if the run.rs test above also checks a second link.
- src/db/worker.rs:337-345 — the reader's `USE <db>` tracking (reader follows `connection.context`) has no test. A regression where the reader stays in the first database would make the catalog/definition/children reads show the wrong database after the user switches; no live test switches database and then explores.
- src/db/worker.rs:~357 `forget_failed_reader` — the reset-on-failure path (next read opens a fresh reader) has no test; a broken reader after a failed read would fail all later explorer reads.
- tests/live.rs — completion `Catalog` and `Health` reads were moved to the reader too (scope: "explorer, catalog, completion, health") but only the explorer is tested under `SET ROWCOUNT`/`SHOWPLAN_XML`. A regression back to `connection.client` for `Command::Catalog` / `Command::Health` / `Definition` passes all tests. Add live tests: catalog object count under `SET ROWCOUNT 2`; health ok under `SET SHOWPLAN_XML ON`. (Catalog under ROWCOUNT is the most likely silent one.)
- tests/live.rs showplan test — does not assert the SET reached the main session (comment says it "must still reach the server"); e.g. a follow-up `select` on the main connection returning a plan rather than rows. Without it, a regression swallowing the SET passes.
- TEXTSIZE (scope line) — no test that a `SET TEXTSIZE` on the session leaves a long definition/catalog read untruncated.
- Cancel/reopen (worker.rs:688-705) resets server session options but `session_set` is not cleared: chip stays after a cancel-reopen. Neither behaviour nor a test exists; at minimum a test fixes the intended behaviour.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
