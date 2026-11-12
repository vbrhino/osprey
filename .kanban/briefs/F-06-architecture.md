# Review brief F-06 — facet: architecture

You review ONE facet of card F-06. You do not fix anything; you do not commit.

## The card
## Story

As a DBA watching activity or waits, I want a tab to refresh itself and show what changed, so that I see trends without re-running.

## Scope

- result tab: refresh every 10 / 30 / 60 s, stop button, changed cells highlighted one cycle
- `delta-key` scripts: `Compare with previous run` turns numeric columns into differences and per-second rates

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] minimum 10 s; a hidden tab sends nothing; a failed run stops the loop and shows the error (tested with a fake clock)
- [ ] a read-only profile refreshes only gate-approved scripts
- [ ] waits with two snapshots 30 s apart give non-negative deltas (tested on data, live check optional)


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

# F-06 review — architecture (round 1)

Scope: `git diff build...HEAD` (8 files). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.
Layering, threading and files touched are fine: pure `model/delta.rs`, UI state in `ui/app/refresh.rs`, run goes through the existing DB-thread channel, no new traits or generics.

## Findings

1. `src/ui/app/refresh.rs:73-78, 253` — changed cells are computed (`Refresh::changed`) but never drawn. The only reader is the `"{n} changed"` label in `show_refresh_menu`. No grid or `view.rs` code reads it. Scope and architecture.md:1255 both say changed cells are highlighted for one cycle. This is a missing feature, not taste. Fix: pass `changed` for the active tab to the grid renderer and tint those cells. Clear it on the next run (`send_refresh` already does).
2. `src/ui/app/refresh.rs:107-121` — architecture.md:1254 says a hidden tab stops the refresh. Here a hidden tab keeps its `Refresh` and resumes when shown again, with a stale `next_at`, so it fires at once with no stop. Nothing is sent while hidden, which meets the acceptance criterion. If "stops" is the contract, drop the refresh when the tab is not active. Otherwise document the pause semantics. Low severity.
3. `src/ui/app/refresh.rs:178-185` — `start_refresh` reads `self.query_sql` for the script, a field global to the app and not per tab. With several tabs, `query_sql` can belong to another tab's last run, so the refresh may run the wrong script. The tab's own sql should be the source (as `tab.editor.text` or a per-tab record). Medium.

## Not findings
- Minimum 10 s is enforced in `Refresh::new` (`MIN_EVERY`).
- The gate check requires `check_read_only` and `Gate::Run { allow_write: false }`, so a read-only profile refreshes only approved scripts.
- A failed run removes the refresh and the tab's status shows the error.
- Compare clamps negative deltas to zero.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
