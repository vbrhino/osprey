# R-20 review — test-coverage, round 1

Checked: `git diff build...HEAD`, `cargo test -q` (10 pass).

Criteria:
- Fold once per row: covered by the existing ASCII test plus the new test; "once" is a perf property, covered by the criterion-4 example run, not a unit test (acceptable).
- Existing tests unchanged: diff only adds a test; stability/NULL tests intact.
- New non-ASCII test (sort.rs:270): fails if folding is dropped (Bob/Zebra vs año ascending) and if non-ASCII rows are not lowercased (descending Élan before élan). Useful, not trivia.

Findings:
- src/model/sort.rs:92 — `folded` uses `str::to_lowercase`, `compare` previously used per-char `char::to_lowercase`. They differ for final sigma (`ΑΣ` -> `ας`, was `ασ`), so "sorts as before" is not strictly true for Greek; no test pins either behaviour. Add a case (e.g. `ΑΣ`, `ασ`, `ασα`) or fold per char (`text.chars().flat_map(char::to_lowercase).collect()`) — minor.
- src/model/sort.rs:271 — the new test has no row whose lowercase is ASCII but is itself non-ASCII (`K` U+212A) nor a mixed ASCII/non-ASCII equal-fold pair (`ÉLAN` vs `élan`); the `is_ascii` branch boundary is only exercised by one-sided pairs — minor.

VERDICT: accept
KANBAN-DONE R-20
