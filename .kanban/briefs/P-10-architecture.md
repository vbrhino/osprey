# Review brief P-10 — facet: architecture

You review ONE facet of card P-10. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want an `Allow writes for next run` toggle on read-only connections, a confirmation before writes on databases that ask for it, and a Cancel button for a running query, so that I stay safe without losing control.

## Scope

- `src/ui/app.rs`: toggle, dialog flow, confirm-writes default and toggle in the connection bar, Cancel button and Esc, tests

## Out of scope

- the explorer's confirm toggle (P-18)

## Acceptance criteria

- [ ] the editor bar of a read-only connection shows the toggle; it resets after the next run is sent or cancelled in the dialog
- [ ] a run goes through `decide`; `Confirm` opens `ConfirmDialog`; confirm sends `Execute` with the decided `allow_write` (true for `Override`), cancel sends nothing; history records only sent runs
- [ ] on `ContextChanged` to a key with no stored setting while the connected profile is `Acceptance` or `Production`: `set_confirm_writes(key, true)`; otherwise nothing is stored (unset = off)
- [ ] the connection bar shows `Confirm writes: on/off` for the current database and toggles it
- [ ] while a query runs: a `Cancel` button and Esc set `worker.cancel`; the status shows `cancelling…` until the worker answers
- [ ] tests on test channels: override flow sends `allow_write: true` once; confirm-writes flow sends nothing on cancel; the acc/prod default is stored only when unset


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
