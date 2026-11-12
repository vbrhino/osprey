# F-23 review — test-coverage, round 2

Scope: round-1 findings against ebb18e7 (`git diff 30e725a..HEAD`). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (1279 + integration, live ignored).

## Round-1 findings

1. LCS middle untested — **fixed**. `schema_diff.rs:335` `a_line_kept_between_changes_stays_the_same_line`: `X B Y` vs `P B Q` keeps `B` as `Same`; a flipped `>=` tie reorders `removed X`/`added P` and fails; the second case checks an insertion inside a changed stretch.
2. Vacuous huge-rewrite test — **fixed**. `schema_diff.rs:477` fixture shares every other line; the middle is 2999×2999, which is past the limit. Asserts exactly 1 `Same` (the trimmed tail). Without the fallback the LCS would keep about 1500, so the test fails.
3. Two connections / swapped sides — **fixed**. `tests/schema_compare.rs:111` connects two profiles, asserts one `ReadSchema` per worker channel, and answers a left-only proc on the left link. A swap draws `▶` and fails; sending both reads to one link fails the per-channel counts.
4. Replaced read not dropped — **fixed**. `ui/schema_compare.rs:462`: answers to the first Compare's ids leave "Reading left…". Without the id check, they would pair and list.
5. Not-connected branch — **fixed**. `tests/schema_compare.rs:146` disconnects the right link before Compare and asserts "Reading right failed: not connected".
6. `status` / `difference_label` — **fixed**. `ui/schema_compare.rs:488` asserts `◀`, `▶`, `≠`, the kind words and "3 differences". "No differences" is asserted in test 4.

## New defects from the fix

None in this facet. The new `same_text` fast path agrees with `lines_of` on blank lines and white space (`trim` and `split_whitespace` use the same Unicode set). `whitespace_only_differences_list_only_when_not_ignored` and the diff tests guard it through `compare`.

VERDICT: accept
KANBAN-DONE F-23
