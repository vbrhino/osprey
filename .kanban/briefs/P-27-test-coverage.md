# Review brief P-27 — facet: test-coverage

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

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
