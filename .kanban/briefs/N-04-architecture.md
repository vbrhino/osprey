# Review brief N-04 — facet: architecture

You review ONE facet of card N-04. You do not fix anything; you do not commit.

## The card
## Story

As the read-only gate, I want a T-SQL token stream without comments, where strings and quoted identifiers are single tokens, so that a keyword inside a string or a comment can neither hide nor fake a statement.

## Scope

- `src/sql/lex.rs`: `TokenKind`, `Token`, `LexError`, `tokenize`, tests

## Out of scope

- any rule about what is allowed (N-05)
- `GO` handling (batches are split before)
- changes to `batch.rs`

## Acceptance criteria

- [ ] `--` comments run to the end of the line; `/* */` comments nest (`/* a /* b */ c */` is one comment); neither yields a token
- [ ] `'it''s'` and `N'x'` are one `String` token each (text includes the quotes and the `N`)
- [ ] `[a]]b]` and `"a""b"` are one `QuotedIdent` token each
- [ ] `@x` and `@@ROWCOUNT` are `Variable`; `#tmp`, `##g`, `dbo`, `sp_help`, `SELECT` are `Word`
- [ ] `42`, `3.14`, `1e5`, `0x1F` are `Number`; `;` is `Semicolon`; every other non-space char is a one-char `Punct`
- [ ] an unterminated string, quoted identifier or block comment is an error, not a token
- [ ] word characters are Unicode alphanumerics plus `_ # $ @` (after the first char)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
