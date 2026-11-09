# M-02 — implement report (r2)

Branch `kanban/M-02`, commit `74ea13a` — "M-02: make the CRLF, line-comment and ]] escape tests able to fail". On top of r1 `a530a44`. Not pushed.

## Findings fixed (test-coverage r1, verdict rework)

| Finding | Change in `src/sql/batch.rs` |
|---|---|
| `crlf_splits_like_lf_and_leaves_no_cr` could not fail — a leftover `\r` was trimmed away in single-line batches | input is now `"SELECT 1\r\nFROM t\r\nGO\r\nSELECT 2"` → `["SELECT 1\nFROM t", "SELECT 2"]`: a surviving CR sits between two lines of the first batch |
| nothing tested that a `--` comment hides a quote/bracket/`/*` | comment text now contains an apostrophe: `"SELECT 1 -- don't start a string here\nGO\nSELECT 2"`; without the `InLineComment` state the apostrophe opens a string and the GO line stops splitting |
| the escaped `]]` inside `[..]` was untested (asymmetric with the `''` string test) | bracket test input is now `"SELECT [a]]\nGO\nb]\nGO\nSELECT 2"` → `["SELECT [a]]\nGO\nb]", "SELECT 2"]` |

Also applied the non-blocking code-guidelines note: `flush` binds `self.batch.trim()` once instead of trimming twice.

## Mutation check (scratch copy in /tmp, repo untouched)

Each mutant built with `rustc --edition 2024 --test`, run against the r2 suite:

| Mutant | r1 | r2 |
|---|---|---|
| drop `\r\n` handling | all 9 pass ✗ | `crlf_splits_like_lf_and_leaves_no_cr` FAILED ✓ |
| drop `--` line-comment transition | all 9 pass ✗ | `go_after_a_line_comment_still_splits` FAILED ✓ |
| drop `]]` escape in brackets | all 9 pass ✗ | `go_in_a_bracket_identifier_does_not_split` FAILED ✓ |
| unmutated copy | 9 pass | 9 pass ✓ |

Each mutant kills exactly one test — no test now covers two of these bugs.

## Files changed

`src/sql/batch.rs` only (15 insertions, 11 deletions: three test bodies + their one-line bug comments, `flush`). No other file, no `Cargo.toml`, no new dependency, no `#[allow(..)]`, no `unwrap`/`expect`, no public item beyond `split_batches`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green (`~/.cargo/bin/cargo`, cargo 1.99.1, target dir `/Users/rhino/.cache/mssql-ui-target`):

- `cargo clippy --all-targets -- -D warnings` → `Finished dev profile`, no warnings
- `cargo fmt --check` (run afterwards) → clean
- `cargo test -q` → `test result: ok. 9 passed; 0 failed` (lib); bin and doc tests 0 tests

## Open points

- Code-guidelines suggestion not taken: replacing the `line`/`batch` buffers with `char_indices` byte offsets and `&script[start..end]` slices. Reviewer called it taste, not a defect (script is split once per Execute, not a hot path); the buffer version stays.
- Unchanged behaviour notes from r1: a lone `\r` (CR-only endings) is content, not a line ending; `/*/` reads as a closed comment; `GO -- x` does not split (architecture review: matches the fixed contract "only token is `GO`"). None is covered by an acceptance criterion.

KANBAN-DONE M-02
