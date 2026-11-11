# Review brief R-12 — facet: test-coverage

You review ONE facet of card R-12. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want a command my connection cannot run to fail visibly, so that a tab never hangs on Running.

## Scope

- `src/ui/link.rs`: `Backend::{kind, events, cancel_flag, connect, execute, disconnect, shutdown}`, `Unsupported`
- `src/ui/app/connection.rs`, `src/ui/app/run.rs`, `src/ui/app.rs` (`on_exit`): use the verbs; `misrouted` deleted

## Out of scope

- the Elastic variant (R-18)

## Acceptance criteria

- [ ] `open_connection`, `send_run`, `disconnect_link` and `on_exit` contain no `match` on `Backend`/`Kind`
- [ ] `Backend::connect(cfg)` builds the engine's config; for Redis a bad database index becomes the engine's `ConnectFailed` (as today, tested)
- [ ] every former `misrouted(..)` call site fails the tab (or the request) with `Unsupported("<what> is not available on <Kind::display>")` shown in the tab status; tested for Explain on a Redis tab
- [ ] `grep -rn misrouted src` is empty; all other tests unchanged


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
