# Review brief P-25 — facet: architecture

You review ONE facet of card P-25. You do not fix anything; you do not commit.

## The card
## Story

As the AI integration, I want one function that turns the app state into a bounded, privacy-aware context, so that every provider and task understands the same inputs and never sees data it was not given.

## Scope

- `src/ai/context.rs`: `AiContext`, `ResultSummary`, `ContextInput`, `build`, `render`, tests

## Out of scope

- prompts (P-26)
- sending (P-27)

## Acceptance criteria

- [ ] `tables` = catalog objects named in the SQL (via `identifier_at`-style matching on tokens: `[s].[t]`, `s.t`, bare `t` matching any schema, dbo first), each with columns and types, at most 30 objects
- [ ] `result` is `None` when `include_rows` is false, whatever `result` holds; else columns + `row_count` + at most 50 rows, each cell cut at 200 chars with `…`
- [ ] no password, host or user name ever appears (the input has none; a test builds a context and asserts the rendered text holds only what the input gave)
- [ ] `render` is deterministic: sections `## Database` (server, database, environment, read-only), `## Schema` (tables as `CREATE TABLE`-like lines), `## SQL` (fenced), `## Selection`, `## Last error`, `## Result`; empty sections omitted; schema first so it can be cached
- [ ] result rows render as a Markdown table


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
