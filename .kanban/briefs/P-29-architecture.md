# Review brief P-29 — facet: architecture

You review ONE facet of card P-29. You do not fix anything; you do not commit.

## The card
## Story

As any user of this open-source tool, I want to configure my own AI commands, mark which are local and pick a default, so that the AI works with whatever setup I have.

## Scope

- `src/ui/settings.rs`: `Settings`, `SettingsAction`, `split_command`, tests

## Out of scope

- HTTP providers (later)

## Acceptance criteria

- [ ] `split_command` splits on whitespace, honours `'…'` and `"…"` and backslash escapes; unclosed quote → `Err`; empty → `Err`
- [ ] the window lists providers (name, command, `local`, default ★); a form with name, one `Command` line, `Local model` checkbox, `Default` checkbox; Save → `Save`, Delete (with confirm) → `Delete`
- [ ] examples shown under the command field: `claude -p`, `qwen`, `ollama run qwen3`; a note: the prompt contains schema, SQL and (when you include them) result rows, so run AI CLIs without tool or file permissions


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
