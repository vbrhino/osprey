# Q-18 implement r1

## Changed files
- `src/kv/mod.rs` (new) — `pub mod command;` only (readonly/reply/protocol/worker are later cards).
- `src/kv/command.rs` (new) — `parse_line`, `quote_arg` exactly as in `.kanban/architecture.md`, plus private
  helpers `read_arg`, `expect_end_of_arg`, `hex_escape`, `hex_digit`, `escape_of`, `text`, `is_blank`,
  `is_bare_byte` and a private `Quote` enum. No public items beyond the two signatures.
- `src/lib.rs` — `pub mod kv;` (one line, alphabetical).

## How it matches sdssplitargs
- Byte-level scan of the line, so a `\xHH` escape contributes a raw byte: `\xc3\xa9` reads back as `é`,
  and a byte sequence that is not UTF-8 (`\xff`) is an error rather than a replacement character — the
  argument type is `String`, so that is the only place the byte model has to give way.
- Double quotes: `\" \\ \n \t \r \b \a \xHH`, any other `\c` → `c`; a `\` at end of input leaves the quote
  unterminated (as in redis).
- Single quotes: everything literal, only `\'` counts; `\\` is not an escape there.
- A quote opens inside a word (`user:"a b"` → one argument) and a closing quote must be followed by
  whitespace or end of input, else error; an unterminated quote is an error.
- Empty quoted argument stays an argument; blank line → empty vec; whitespace runs split once.

## Verification
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All green: fmt clean (`cargo fmt --check` also clean), clippy clean with `-D warnings`,
`cargo test -q` → 702 passed, 0 failed, 5 ignored; the 10 new tests in `kv::command` all pass.

## Tests (10, each naming the bug it catches)
whitespace runs / blank line · double quotes + escapes · `\xHH` as bytes · single quotes literal ·
quote mid-token · empty quoted argument · unterminated quote · quote glued to text · `quote_arg` bare set ·
`quote_arg` → `parse_line` round-trip over empty, spaces, quotes, backslashes, newline/CR/tab, NUL,
`\x41` as literal text, non-ASCII (`café ☕`).

## Open / notes
- Blank set is space, tab, LF, CR. C `isspace` also treats `\v` and `\f` as blanks (redis itself is
  inconsistent here: it skips them between arguments but keeps them inside an unquoted word). Not in the
  acceptance criteria; a `\v` in a key stays part of the key.
- Nothing else on the board touched; no `Cargo.toml` change, no new dependency.
- Commit `6d7787e Q-18: Redis: parse and quote command lines` on `kanban/Q-18`, not pushed.

KANBAN-DONE Q-18
