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


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
