# P-15 review — code-guidelines (r2)

Re-review of the r1 findings against HEAD 56212a7 (`src/ui/complete.rs`). Later commits only added behaviour/tests; none of the r1 findings was addressed.

## Must fix (still open)

- `src/ui/complete.rs:221` + `:54` — `trigger` still calls `named(..)` just for `.is_empty()`, then `complete` calls it again: two catalog scans + a throwaway `Vec` per keystroke. Return the objects in `Trigger::Columns` or use `any`.
- `src/ui/complete.rs:196-204` — `statement` still takes the `Vec` by value and returns `tokens[since..].to_vec()`: a second allocation + copy. Take `&[Token]` and return the sub-slice (or `drain(..since)`).
- `src/ui/complete.rs:497`, `:559`, `:582` — the backward `while let Some(ch) = text[..start].chars().next_back()` word scan is still written three times (`word_before`, `part_before`, `word_around`; `open_before` at `:540` is a fourth variant). Extract one `word_start(text, index)`.

## Should fix (still open)

- `src/ui/complete.rs:229` — `Trigger::Objects(Some(object.schema.clone()))` clones an owned `String`; hold `Option<&'a str>`.
- `src/ui/complete.rs:515-522` — `unquote` always allocates (`to_string`, `format!`, `replace`); return `Cow<'_, str>`.
- `src/ui/complete.rs:36` — `scanned` still tokenizes before/independent of the comment path only partly: the comment check now precedes it (`:33`), so that part is fixed; the rest of `should fix` below stands.
- `src/ui/complete.rs:215-236` — `if last.kind == Punct && last.text == "."` chains and `*tokens.get(tokens.len().checked_sub(2)?)?` still not a `match` / slice pattern.
- `src/ui/complete.rs:160` — `Match::candidate(&self)` still called only on consumed values (`:76`); take `self`.

## Fixed

- Comment early return before `tokenize` (r1 `:32-35`): now `in_line_comment` is checked at `:33` before `scanned`.

VERDICT: rework

KANBAN-DONE P-15
