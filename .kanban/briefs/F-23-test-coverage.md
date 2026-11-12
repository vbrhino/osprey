# Review brief F-23 — facet: test-coverage

You review ONE facet of card F-23. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to compare TST with ACC, so that I see which procs or columns differ before a release.

## Scope

- pick two connections/databases → objects only left, only right, different; click → text diff of definitions or column lists

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a proc changed on one side is listed with a line diff; whitespace-only differences can be ignored (tested on fixtures)
- [ ] a column type change is shown
- [ ] 5 000 objects compare in under 5 s after fetch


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

# F-23 review — test-coverage, round 1

Scope: `git diff build...HEAD` (eb41e82, 30e725a). `cargo test -q schema`: 26 pass; live test ignored without a server.

## Findings

1. `src/model/schema_diff.rs:167-208` (`diff_middle`) — the LCS table and backtrack are never run on a middle that has a common line. Each fixture has a middle of 1×1 (`a_changed_proc…`, `a_real_change…`, `a_column_type_change…`), a middle with no common line (perf test: every line differs, `a` vs `b`), or one above `MATCH_LIMIT`. Head/tail trimming alone passes all of them. — AC1 "listed with a line diff": a wrong LCS index or a flipped `>=` would emit a common line as removed and added (or drop it), and no test would fail. Add a fixture such as `A\nX\nB\nY\nC` vs `A\nP\nB\nQ\nC` that asserts `B` stays `Same` between the changes, plus one with a pure insertion inside a changed stretch.

2. `src/model/schema_diff.rs:370-384` (`a_huge_rewrite_diffs_as_removed_then_added`) — catches no bug. With 3000 distinct lines per side the LCS path gives the same output (every `common` is 0, `>=` picks removed until left runs out, then added), so deleting the `MATCH_LIMIT` fallback leaves the test green. The test name claims to guard the fallback. Use a fixture above the limit that does share lines (e.g. every other line equal), and assert there is no `Same` in the middle.

3. `src/ui/app/tests/schema_compare.rs:714-759` — the comment says swapped sides would fail the test, but it would not: one side holds `SELECT *` and the other `SELECT id`, so swapped answers still draw `≠ dbo.GetOrders`. Both sides also read from the same single connection, so nothing tests the story's point: two connections (TST vs ACC), with each read sent to its own link (`send_to(ask.profile_id, …)` in `src/ui/app/schema_compare.rs:658`). A bug that sends both reads to the active link, or swaps them, passes. Connect two profiles, set the right side to the second one, assert each `ReadSchema` lands on its own worker's channel, and use a left-only object so the drawn `◀` (not `▶`) shows the side.

4. `src/ui/schema_compare.rs:105-113` (`file`) — "an answer of a read that was replaced is dropped" is untested. Press Compare twice, answer the first ids, and assert nothing lists. Without this, a late answer to a first click could pair with a fresh one and show a wrong comparison.

5. `src/ui/app/schema_compare.rs:665-668` — the branch for a connection that closed before the read went out (filed as `not connected`) is untested. If it breaks, the window stays on "Reading left…" forever. Close the link between opening and Compare, and assert the failure line.

6. `src/ui/schema_compare.rs:186-200, 289-303` (`status`, `difference_label`) — pure helpers that are only partly covered. The tests reach `≠` and "Reading left failed" only. `◀`/`▶` and `No differences` / `N differences` are never checked, so a swapped mark or a missing "No differences" after a clean compare would pass. One model-level test over the label and status strings covers this.

AC2 (column type) is covered at model level, and its catalog text form by `tests/live.rs:812` (live, ignored by default). AC3 is covered by `five_thousand_objects_compare_within_five_seconds` (reversed right side catches quadratic pairing).

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
