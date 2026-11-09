# M-02 review — test-coverage r1

Method: `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (9 tests). Mutation-tested `batch.rs` standalone (copy in scratchpad, no project files touched).

| Mutation | Result |
|---|---|
| drop `\r\n` handling | all 9 pass ✗ |
| drop `--` line-comment state | all 9 pass ✗ |
| drop `]]` escape in brackets | all 9 pass ✗ |
| drop `line_start == Normal` check | 3 fail ✓ |
| drop `''` escape | all pass. Not a gap: toggling on each `'` gives the same state at line ends |

## Findings

- `src/sql/batch.rs:192` `crlf_splits_like_lf_and_leaves_no_cr`: can't fail. The AC "no `\r` remains in the batches" is untested. With CRLF handling removed, `"GO\r"` still trims to `GO` and the trailing `\r` of each single-line batch is trimmed away. Fix: use a multi-line batch, e.g. `"SELECT 1\r\nFROM t\r\nGO\r\nSELECT 2"` → `["SELECT 1\nFROM t", "SELECT 2"]`. I checked that this probe fails on the mutant.
- `src/sql/batch.rs:185` `go_after_a_line_comment_still_splits`: only catches a line comment that fails to reset at the newline. Nothing tests that a line comment hides a quote, bracket or `/*`. With the `--` state deleted, the suite stays green, but `SELECT 1 -- don't\nGO\nSELECT 2` would stop splitting, because the apostrophe opens a string. That is a real, common script shape. Fix: put a `'` (or `[`/`/*`) in the comment text of this test.
- `src/sql/batch.rs:179` `go_in_a_bracket_identifier_does_not_split`: nothing tests the escaped `]]` inside `[..]`, so deleting that branch goes unnoticed. The string test checks the analogous `''` escape, so the omission is inconsistent. `[a]]\nGO\nb]` would split wrongly if the escape broke. Fix: add `]]` to the bracket test.

VERDICT: rework
KANBAN-DONE M-02
