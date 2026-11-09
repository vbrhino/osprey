# M-02 — implement report (r1)

Branch `kanban/M-02`, commit `a530a44` — "M-02: Split a SQL script into batches on GO lines". Not pushed.

## Files changed

| File | Content |
|---|---|
| `src/sql/batch.rs` | only file touched (202 insertions): `split_batches` + private `State`/`Splitter` + `#[cfg(test)] mod tests` (9 tests) |

No other file, no `Cargo.toml`, no new dependency.

## Implementation

- Signature and doc comment are verbatim from `.kanban/architecture.md`; no public item added beyond `split_batches`.
- One pass over `script.chars()` (`Peekable`) in private `Splitter`: states `Normal`, `InString` (`''`), `InBracket` (`]]`), `InBlockComment` (`/* … */`, not nested), `InLineComment` (`--` to end of line`).
- Two-character sequences (`/*`, `--`, `''`, `]]`, `*/`) are consumed as one unit by `eat`, so an escaped quote/bracket cannot open or close a region by accident.
- A line splits only when `line_start == Normal` **and** `line.trim().eq_ignore_ascii_case("go")` — so `GOTO x`, `SELECT 1 GO`, `GO2` do not split.
- `InLineComment` is closed at the line ending, so the state at the start of the next line is `Normal` again and a following `GO` still splits.
- `\r` directly before `\n` is swallowed as part of the line ending; every line is re-joined with `\n`, so no `\r` survives in a batch.
- Batches are `trim()`ed and empty/whitespace-only batches are never pushed (trailing `GO`, `GO\nGO`, blank lines).
- No `unwrap`/`expect`, no `#[allow(..)]`, no comments restating code; every private helper with non-obvious behaviour has a one-line doc, `line_start` field documented.

## Tests (each names the bug it catches)

| Test | Bug it catches |
|---|---|
| `go_line_splits_the_script` | GO line does not end the preceding batch |
| `go_line_is_case_insensitive_and_whitespace_tolerant` | match is case-sensitive or requires an exact `GO` line |
| `go_inside_a_line_does_not_split` | substring/prefix match splits `GOTO x`, `SELECT 1 GO`, `GO2` |
| `go_in_a_multiline_string_does_not_split` | string state lost across a newline or an escaped `''` |
| `go_in_a_block_comment_does_not_split` | block comment state lost across a newline |
| `go_in_a_bracket_identifier_does_not_split` | bracket identifier state lost across a newline |
| `go_after_a_line_comment_still_splits` | `--` comment left open at the newline, swallowing the next GO |
| `crlf_splits_like_lf_and_leaves_no_cr` | CRLF seen as two endings / `\r` left in the batch text |
| `blank_batches_are_dropped` | empty batch emitted for trailing GO, `GO\nGO`, whitespace-only input |

All five acceptance criteria are covered; no test of a private helper, no coverage-only test.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green (`~/.cargo/bin/cargo`, cargo 1.99.1, target dir `/Users/rhino/.cache/mssql-ui-target`):

- `cargo clippy --all-targets -- -D warnings` → `Finished dev profile`, no warnings
- `cargo fmt --check` (run afterwards) → clean
- `cargo test -q` → `test result: ok. 9 passed; 0 failed` (lib); bin and doc tests 0 tests

## Open points

- A lone `\r` (old-Mac line ending, not `\r\n`) is treated as ordinary content, per the brief's wording ("treat `\r` before `\n` as part of the line ending"). If the board wants CR-only endings split too, that is a one-line change in `Splitter::run`.
- `/*/` (unterminated in T-SQL) is read as a closed comment — the simple, non-nested scan the brief asks for; no criterion covers it.

KANBAN-DONE M-02
