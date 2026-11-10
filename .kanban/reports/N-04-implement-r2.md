# N-04 — implement report (r2)

Branch `kanban/N-04`, commit `9352c57` — "N-04: cover comment/number/Unicode edges, lone CR ends a line comment, drop the dead bump branch". Not pushed. Round 1 was `935060f`.

## Changed files

| File | Change |
|---|---|
| `src/sql/lex.rs` | only file touched (+137 / −69): `skip_line_comment` ends at `\r` too; `bump` replaced by `eat_if`; `scan` restructured; tests 12 → 16 |

Public surface unchanged (`TokenKind`, `Token`, `LexError`, `tokenize` as in `architecture.md`). `Cargo.toml`, `sql/mod.rs`, `batch.rs`, `readonly.rs` untouched.

## Findings from round 1 and what I did

| Facet | Finding | Fix |
|---|---|---|
| test-coverage | number test had no adjacent word; `is_alphanumeric` mutations survived | `numbers_stop_before_the_next_word` now lexes `42SELECT 3.14AS 1e5x 0x1Fg` → `Number` + `Word` per pair |
| test-coverage | no construct opener inside a comment | new `a_block_comment_hides_a_string_and_a_line_comment_opener` (`/* don't -- */`) and `a_line_comment_hides_a_block_comment_opener` (`-- /* … \nDELETE …`) |
| test-coverage | AC7 words all ASCII-initial | `words_and_variables_take_unicode_letters` now has `été` (non-ASCII initial) and `x٣` (non-ASCII digit, U+0663); `[Ünïcode]` dropped from it — a quoted ident never touches the word rules |
| test-coverage | doubled closer at EOF, unclosed outer comment untested | `unterminated_constructs_are_errors` adds `'abc''` and `[a]]`; `block_comments_nest` adds `/* a /* b */ SELECT 1` → `UnterminatedComment` |
| test-coverage | lowercase `n'…'`, leading-dot number, exponent sign untested | `n_prefix_is_part_of_the_string` adds `n'y'`; new `numbers_take_a_leading_dot_and_a_signed_exponent` (`.5 1e-5 1.5E+3`) |
| test-coverage | no `--` comment running to end of input | second assertion in `line_comment_hides_the_keyword_on_its_line` |
| code-guidelines | test comment claimed "dotted names stay whole" while `a$b` was the case | reworded to "`#` starts a word and `$` continues one" |
| code-guidelines | `bump`'s `None => end` arm unreachable | `bump` gone; `eat_if(chars, pred) -> Option<usize>` (peek + consume + index) and `eat` is now `eat_if(…).is_some()` |
| code-guidelines | 8× repeated `Ok(Some((kind, end)))` | comment arms `return Ok(None)` first; the rest is one `match` producing `(kind, end)`, wrapped once |
| architecture (out of facet) | lone `\r` and `--` comments | `skip_line_comment` now stops at `\n` **or** `\r`; pinned by `a_line_comment_ends_at_a_lone_carriage_return` — see open points |

## Mutation check (evidence the new tests bite)

Applied each mutation to `src/sql/lex.rs`, ran `cargo test -q --lib lex`, restored. All 12 caught:

| Mutation | Result |
|---|---|
| decimal scan `is_ascii_digit` → `is_alphanumeric` | caught (`42SELECT`, `3.14AS`) |
| hex scan `is_ascii_hexdigit` → `is_alphanumeric` | caught (`0x1Fg`) |
| `is_word_start` → `is_ascii_alphabetic` | caught (`été`) |
| `is_word_continue` → `is_ascii_alphanumeric` | caught (`x٣`) |
| drop lowercase `n'…'` | caught |
| line comment ends only at `\n` | caught (`\rDELETE`) |
| drop leading-dot number branch | caught (`.5`) |
| drop exponent-sign handling | caught (`1e-5`, `1.5E+3`) |
| `'` inside a block comment opens a string | caught (`/* don't -- */`) |
| `/*` inside a line comment opens a block comment | caught (`-- /* … \nDELETE`) |
| doubled closer ends the quoted run | caught (`'abc''`, `[a]]`) |
| nesting closes at the first `*/` | caught (`/* a /* b */ …`) |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green (`~/.cargo/bin/cargo`, cargo 1.99.1, macOS, shared target dir):

- `cargo clippy --all-targets -- -D warnings` — exit 0, no warnings (needed one let-chain in `scan_number`: `if first == '0' && let Some(hex) = eat_if(..)`, edition 2024)
- `cargo test -q` — 109 passed, 0 failed, 2 ignored (unit; 16 `sql::lex` tests), 6 ignored (`tests/live.rs`), 2 passed (example tests)
- `cargo fmt --check` — clean; no `#[allow]`, no `unwrap()`/`expect()` outside `mod tests`

No connection to any server; port 1433 untouched.

## Open points

- **Lone `\r` inside a `--` comment — chosen fail-closed, not confirmed against a server.** The architecture
  review asked to confirm how SQL Server ends a line comment at a lone `\r`; that needs a live server, which
  this card may not contact (1433 is a tunnel to a client's server). Both directions are possible, so the
  lexer takes the safe one: a `--` comment stops at `\n` **or** `\r`. If the server in fact keeps the
  comment open past a `\r`, the gate sees tokens the server ignores and refuses a script it did not need to
  refuse (fail closed). The reverse — comment running past `\r` while the server ended it — would hide a
  keyword from the gate, which is the direction that must not happen. Pinned by
  `a_line_comment_ends_at_a_lone_carriage_return`.
- **Related, for N-05 / the functional review**: `sql/batch.rs` (M-02, already merged) treats a lone `\r` as
  an ordinary character inside a line, so `GO` after a lone `\r` splits a batch there while the lexer ends a
  comment at it. Different question (batch splitting vs. comment extent), no conflict for the gate — the
  split happens before `tokenize` — but worth one look when the gate is built.
- Unchanged from r1: `n'…'` matched case-insensitively; `1e` without digits lexes as one `Number`; hex only
  after a leading `0`; bare `@` is a `Variable`; `>=`/`<=`/`<>` stay two one-char `Punct`.

KANBAN-DONE N-04
