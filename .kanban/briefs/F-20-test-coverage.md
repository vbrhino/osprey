# Review brief F-20 — facet: test-coverage

You review ONE facet of card F-20. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to find every proc, view or column that mentions a word, so that impact analysis is one search.

## Scope

- palette mode `Search everywhere`: names, column names and `sys.sql_modules.definition LIKE` across chosen databases; Enter opens the definition at the match

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a string inside a proc body finds the proc (live test)
- [ ] results stream per database; cancel stops the rest
- [ ] each match shows database.schema.object and kind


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

# F-20 review — test-coverage (round 2, re-review)

`cargo test -q` passes (1201 + others). Round-1 findings:

1. `find_ignoring_case` / OpenHit path — mostly fixed: unit test covers case, first occurrence (char index with `é`), absent, empty; `opening_a_hit_asks_for_its_definition_and_stops_the_search` covers the Definition command, `definition_find` set and cleared, search ended; `reveal_puts_the_cursor_at_the_character` covers the editor side. **Residual:** nothing ties the two halves. src/ui/app/panels.rs:~362-368 (`tab.editor.reveal(index)` after `set_text`) is not asserted: delete the call, or pass the wrong index, and every test still passes. The app test checks only `editor.text` and `definition_find == None`. Add an assertion that the editor holds the reveal target (e.g. a `#[cfg(test)]`/`pub(crate)` accessor on `Editor::reveal`) equal to the index of `needle` in the arriving text, in `opening_a_hit_asks_for_its_definition_and_stops_the_search`. This is the card's "opens the definition at the match".
2. Streaming / failure / stale ids — fixed (`everywhere_hits_stream_in_a_failure_is_told_and_a_stale_answer_is_dropped`: hits accumulate across databases, `b: denied` shown, stale id dropped after a restart, nothing asked after last db). Profile-id mismatch still untested; non-blocking.
3. Scope fallback — fixed (current database without "All databases"; "All" before the tree is listed shows the notice). "No database at all → nothing sent" untested; non-blocking.
4. Live test — fixed (column hit with `column`, view and function kinds). Multi-database live check absent; non-blocking, unit test covers per-database streaming.
5. Palette — fixed (Esc → `CancelSearch`, empty/no-hit Enter → nothing, search keeps the palette open, scope flag reaches `Search`, click → `OpenHit`, column/name labels, `HIT_LIMIT` cap and notice). Cancel *button* click untested; non-blocking (same action as Esc).
6. `search_query` / `catalog::search` mapping — unchanged, was already judged acceptable.

No new defects from the fix commit's tests.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
