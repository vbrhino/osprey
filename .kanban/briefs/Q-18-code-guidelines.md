# Review brief Q-18 — facet: code-guidelines

You review ONE facet of card Q-18. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to type Redis commands like in redis-cli, quotes included, so that keys with spaces work.

## Scope

- new `src/kv/mod.rs` (`pub mod command;`), `src/lib.rs` (`pub mod kv;`), new `src/kv/command.rs`

## Out of scope

- running commands (Q-21)

## Acceptance criteria

- [ ] `parse_line("GET user:1")` → `["GET","user:1"]`; runs of whitespace split once; empty line → empty vec
- [ ] double quotes keep spaces and read `\" \\ \n \t \xHH`; single quotes keep everything literal except `\'`
- [ ] an unterminated quote, or a quote followed directly by a non-space, is an error
- [ ] `quote_arg`: bare for `[A-Za-z0-9:_.-]+`, else double-quoted with escapes; `parse_line(quote_arg(x)) == [x]` for empty, spaces, quotes, backslashes, newline, non-ASCII (tested)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
