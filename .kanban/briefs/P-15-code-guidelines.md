# Review brief P-15 — facet: code-guidelines

You review ONE facet of card P-15. You do not fix anything; you do not commit.

## The card
## Story

As a user typing SQL, I want table, column and keyword suggestions from the real catalog, so that I write correct names without looking them up.

## Scope

- `src/ui/complete.rs`: `Candidate`, `complete`, `identifier_at`, tests

## Out of scope

- the popup (P-16)

## Acceptance criteria

- [ ] after `FROM`, `JOIN`, `UPDATE`, `INTO` (also after `,` in a FROM list): tables and views, `schema.name` inserted as `[schema].[name]` unless the schema is `dbo` (then `[name]`)
- [ ] after `x.` where `x` is an alias (`FROM t x`, `FROM t AS x`) or a table name in the statement: the columns of that table, in column order
- [ ] elsewhere: columns of the tables in the statement's FROM/JOIN, then tables, then T-SQL keywords
- [ ] the word before the cursor filters: case-insensitive prefix matches first, then substring; the returned range is that word, so accepting replaces it
- [ ] inside a string or comment: no candidates
- [ ] `identifier_at` returns `(Some("s"), "t")` for `[s].[t]` and `s.t`, `(None, "t")` for `t`, with the cursor anywhere in it
- [ ] 1 000 objects × 20 columns: `complete` runs in < 2 ms (release; test with a timing assert behind `#[ignore]`)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
