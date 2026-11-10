# P-15 review — code-guidelines (r1)

Scope: `git diff build...HEAD` = `src/ui/complete.rs` only.
Checks: `cargo fmt --check` ok, `cargo clippy --all-targets -- -D warnings` ok, `cargo test -q` ok (299 passed),
release `--include-ignored` for `complete` ok (13 passed, timing test included). No `#[allow(..)]`.

## Must fix

- `src/ui/complete.rs:204` + `:48` — `trigger` calls `named(..)` only to test `.is_empty()`, then `complete` calls `named(..)` again: two full catalog scans and a throwaway `Vec<&CatalogObject>` on the hot path (runs per keystroke, 1 000 objects). Return the objects in `Trigger::Columns` (e.g. `Columns(Vec<&'a CatalogObject>)`), or test with an `any` over the catalog without collecting.
- `src/ui/complete.rs:180-188` — `statement` takes the token `Vec` by value and returns `tokens[since..].to_vec()`: a second allocation + copy of every token of the statement. Borrow instead: take `&[Token]` and return `&tokens[since..]` (or `tokens.split_off(since)` / `drain(..since)` if ownership is wanted).
- `src/ui/complete.rs:477-483`, `:534-540`, `:557-563` — the same backward word scan (`while let Some(ch) = text[..start].chars().next_back() { if !is_word_char(ch) break; start -= len }`) is written three times. Extract one `word_start(text, index) -> usize` and use it in `word_before`, `part_before` and `word_around`; `word_after` already plays that role forward.

## Should fix

- `src/ui/complete.rs:212` — `Trigger::Objects(Some(object.schema.clone()))` clones a `String` the catalog already owns; make `Trigger<'a>` hold `Option<&'a str>` (it is passed on as `schema.as_deref()` at `:54` anyway).
- `src/ui/complete.rs:496-504` — `unquote` always allocates: `text.to_string()` for a plain word, and for a quoted one `format!("{close}{close}")` + `close.to_string()` + `replace` even when nothing is doubled. Return `Cow<'_, str>`, borrowing when unquoted or when the inner text holds no doubled closer.
- `src/ui/complete.rs:32-35` — `tokenize(&text[..word.end])` runs before the `in_line_comment` early return, which itself tokenizes `text[..open]` again (`:465`). Move the `tokenize` call below the comment check so the comment case does not lex twice.
- `src/ui/complete.rs:197-220` and `:318-330` — `if last.kind == Punct && last.text == "."` / `"," ` chains and the `if/else if` on `(kind, text)` in `in_table_list` read better as a `match (token.kind, token.text)`, per the brief's "match over chains". Also `:199` `*tokens.get(tokens.len().checked_sub(2)?)?` → slice pattern `let [.., before, last] = tokens else { .. }`.
- `src/ui/complete.rs:154` — `Match::candidate(&self)` is only called on values consumed by `into_iter()` (`:70`); take `self`.

VERDICT: rework
KANBAN-DONE P-15
