# Review brief P-27 — facet: architecture

You review ONE facet of card P-27. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want the app to run my AI command (e.g. `claude -p` or `qwen`) with the prompt on stdin and show its answer as it streams, so that any AI setup works and the UI never waits.

## Scope

- `src/ai/runner.rs`: `AiCommand`, `AiEvent`, `AiHandle`, `spawn`, tests

## Out of scope

- choosing the provider (the app)

## Acceptance criteria

- [ ] the program is spawned directly with its args (`std::process::Command`, never through a shell); stdin gets the prompt then closes; stdout is read in chunks and sent as `Chunk` (UTF-8, split chunks re-joined at char boundaries)
- [ ] exit 0 → `Done`; non-zero → `Failed` with the last 20 stderr lines; spawn error (e.g. not found) → `Failed("cannot start <program>: <error>")`
- [ ] no output for 300 s → the process is killed and `Failed("timeout")`
- [ ] `Cancel` kills the running process; its later output is not sent; `Failed("cancelled")`
- [ ] a new `Run` while one runs cancels the old one first
- [ ] tests use `sh -c` / `printf` / `cat` programs from the test (Unix only, `#[cfg(unix)]`): echo of stdin, non-zero exit with stderr, cancel of `sleep 30` within 1 s, chunk order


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
