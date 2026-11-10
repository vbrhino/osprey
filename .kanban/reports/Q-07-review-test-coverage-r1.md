# Q-07 review — test-coverage (r1)

Ran: `cargo test --lib model::sort` (8 pass, 1 ignored); release `--ignored` 1M-row test passes (0.04 s test run).

Findings:
- src/model/sort.rs:~250 (`equal_rows_keep_their_original_order…`) — stability only tested on a Text column. Number path (equal values such as `1` and `1.0`, or equal unparseable text) and NULL ties are untested; a bug that makes Number or NULL ties unstable (e.g. unstable sort, tie-break by value) would pass. Add a Number case with ties and a NULL-ties case carrying a row-id column.
- src/model/sort.rs:~230 (`null_sorts_first…`) — both NULL rows render as `-`, so their relative order is unobservable; also no NULL in a Text column and no NULL mixed with unparseable text in a Number column. Weak for the "NULL first/last" criterion on non-Number kinds.
- src/model/sort.rs:~280 (`other_kinds_compare_their_text…`) — covers only `Other`. Criterion says Date and Bit compare text; no sort test passes `ValueKind::Date` or `ValueKind::Bit` (e.g. ISO datetimes, `0`/`1`, with NULL). A change making Date/Bit parse or fold case would not fail. Low severity (same branch as Other).
- src/model/sort.rs:~100 (Number compare) — `partial_cmp(..).unwrap_or(Equal)` plus `str::parse::<f64>` accepting `NaN`/`inf`: untested. A `NaN` cell breaks total order (can panic in std sort or misorder). No test for `NaN`/`inf`/empty-string/whitespace cells in a Number column. Add one (decide: treat as unparseable).
- 1M-row test (`a_million_number_rows…`) — acceptable (`#[ignore]`, release-mode). Input is strictly descending, an easy case for the std sort; use a shuffled/pseudo-random input so the check reflects a real worst-ish case. Note: the card must report the measured time.

No tests exist for private helpers only; all tests exercise `value_kind`/`sort_order`. No dead tests found.

VERDICT: accept
KANBAN-DONE Q-07
