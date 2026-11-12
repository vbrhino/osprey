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
KANBAN-DONE F-23
