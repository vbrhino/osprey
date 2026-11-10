# Review brief P-15 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-15 review — architecture (r1)

Checked: `git diff build...HEAD` touches only `src/ui/complete.rs` (no `Cargo.toml`, `lib.rs`, `mod.rs`; `pub mod complete;` was already in `ui/mod.rs`). `Candidate`, `complete` and `identifier_at` match the signatures in `.kanban/architecture.md` exactly. The module is pure: no I/O, no threads, no channels, no egui. It reuses `sql::lex::tokenize` and `db::catalog::{CatalogObject, quote_ident}` and does not copy them. It adds no traits, generics or public types beyond the contract. `cargo fmt --check`, `clippy -D warnings` and the tests pass; the ignored 1 000×20 timing test passes in release.

## Findings

None in this facet.

## Outside this facet (for the code/test reviewers, not blocking here)

- `src/ui/complete.rs:491` — `is_word_char` rejects digits, so `word_before` stops at a digit. Typing `t1` or `Order2` returns an empty filter and an empty range, so accepting inserts the candidate next to the word instead of replacing it. This breaks the AC "the returned range is that word". The doc comment ("First character of a name") does not match how the function is used, which is for every character of the word.
- `src/ui/complete.rs:30-33,461` — every call tokenizes the whole text up to the cursor, and `in_line_comment` tokenizes it a second time. This runs on the UI thread on every keystroke (P-16). The 2 ms test uses only a short text. This is fine for normal scripts; keep it in mind if very large scripts become a use case.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
