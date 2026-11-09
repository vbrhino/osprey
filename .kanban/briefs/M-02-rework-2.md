# M-02 — Split a SQL script into batches on GO lines

You implement card M-02 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/M-02-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `pub fn split_batches(script: &str) -> Vec<String>` in `src/sql/batch.rs` (signature and doc in
`.kanban/architecture.md`). See the acceptance criteria in the card; each one needs a test.

## Constraints
- One pass over the chars with a small state machine: Normal, InString ('…', `''` is an escaped quote),
  InBracket ([…], `]]` is an escaped bracket), InBlockComment (/* … */, not nested), InLineComment (-- to end of line).
- A line splits only if, in state Normal at its start, its trimmed content equals "go" case-insensitively.
- Handle `\r\n` by treating `\r` before `\n` as part of the line ending.

## Pointers
- `.kanban/architecture.md` — the signature.

## Boundaries
Only `src/sql/batch.rs`.

## Acceptance criteria
- [ ] `"SELECT 1\nGO\nSELECT 2"` → `["SELECT 1", "SELECT 2"]`
- [ ] `go`, `Go` and `  GO  ` (alone on a line, any case, surrounding whitespace) split; `GOTO x` and `SELECT 1 GO` do not
- [ ] a `GO` line inside a multi-line '…' string (including one with an escaped `''`), a multi-line /* */ comment, or a multi-line [..] identifier does not split
- [ ] `\r\n` line endings split the same as `\n`, and no `\r` remains in the batches
- [ ] batches are trimmed; empty or whitespace-only batches (e.g. a trailing GO, `GO\nGO`) are dropped

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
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



