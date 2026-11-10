# N-04 — implement report (r1)

Branch `kanban/N-04`, commit `935060f` — "N-04: T-SQL lexer tokenize with nested comments, quoted runs, Unicode words". Not pushed.

## Changed files

| File | Change |
|---|---|
| `src/sql/lex.rs` | only file touched (+430 lines): `TokenKind`, `Token`, `LexError`, `tokenize` exactly as in `architecture.md`, private helpers, 12 tests |

No other file changed; `Cargo.toml`, `src/sql/mod.rs`, `batch.rs`, `readonly.rs` untouched.

## Shape

`tokenize` walks `sql.char_indices()` once through a `Peekable`, dispatches on the first char, and pushes
`Token { kind, text: &sql[start..end] }` — no regex, no per-token allocation, no second pass. Private
helpers: `scan` (dispatch, `None` for a consumed comment), `scan_quoted` (`'…'`, `"…"`, `[…]` with the
closing char doubled inside), `scan_number`, `skip_line_comment`, `skip_block_comment` (depth counter,
nests), `eat` / `bump` / `eat_while` (index-cursor helpers, same `eat` idiom as `batch.rs`),
`is_word_start` / `is_word_continue`.

Public surface is exactly the four items of `architecture.md`; nothing else is `pub`.

## Acceptance criteria

| Criterion | Where |
|---|---|
| `--` to end of line, `/* */` nests, neither yields a token | `line_comment_hides_the_keyword_on_its_line`, `block_comments_nest` |
| `'it''s'`, `N'x'` one `String` each (text includes quotes and `N`) | `doubled_apostrophe_stays_inside_a_string`, `n_prefix_is_part_of_the_string` |
| `[a]]b]`, `"a""b"` one `QuotedIdent` each | `doubled_closing_quote_stays_inside_a_quoted_identifier` |
| `@x`, `@@ROWCOUNT` `Variable`; `#tmp`, `##g`, `dbo`, `sp_help` `Word` | `variables_are_one_token`, `hash_and_dollar_names_are_words` |
| `42`, `3.14`, `1e5`, `0x1F` `Number`; `;` `Semicolon`; other non-space chars one-char `Punct` | `numbers_stop_before_the_next_word`, `semicolon_is_its_own_kind_and_other_symbols_are_single_chars` |
| unterminated string / quoted ident / block comment → error, not a token | `unterminated_constructs_are_errors` |
| word chars are Unicode alphanumerics plus `_ # $ @` after the first | `words_and_variables_take_unicode_letters` |
| (gate's real need) token text is the input slice, whitespace dropped | `token_text_is_the_input_slice` |

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green (`~/.cargo/bin/cargo`, cargo 1.99.1, macOS, shared target dir `/Users/rhino/.cache/mssql-ui-target`):

- `cargo clippy --all-targets -- -D warnings` — exit 0, no warnings
- `cargo test -q` — 105 passed, 0 failed, 2 ignored (unit, +12 new `sql::lex` tests), 6 ignored (`tests/live.rs`), 2 passed (example tests)
- `cargo fmt --check` — clean

No connection to any server; port 1433 untouched.

## Decisions and open points

- **`N'…'` is matched case-insensitively** (`n'x'` is also one `String`). The brief writes `N`; SQL Server
  accepts both, and treating a lowercase `n` as a word would leave a stray word in front of the string.
- **Exponent is greedy about the marker**: `1e` (no digit after) lexes as `Number("1e")` rather than
  `Number("1") + Word("e")`. Invalid T-SQL either way, and a space still ends the number, which is the only
  property the gate needs.
- **Hex only after a leading `0`**: `0x1F` is one `Number`; `10x2` is `Number("10") + Word("x2")`, matching
  T-SQL, which has no other hex form.
- **`@` alone** lexes as `Variable("@")` (T-SQL has no such token); the gate sees an unrecognised word-like
  token and fails closed.
- **Multi-char operators stay split**: `>=`, `<=`, `<>` are two one-char `Punct` tokens, as the brief's
  "every other non-space char is a one-char Punct" requires. Nothing in the gate needs them joined.
- `LexError` keeps the derives from `architecture.md` (no `Copy`); `scan_quoted` receives the error value to
  report, which is why it takes an `unterminated: LexError` parameter.

KANBAN-DONE N-04
