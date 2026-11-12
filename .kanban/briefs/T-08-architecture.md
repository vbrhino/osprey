# Review brief T-08 — facet: architecture

You review ONE facet of card T-08. You do not fix anything; you do not commit.

## The card
## Story

As a user of tables with hundreds of columns, I want scrolling under 8 ms per frame, so that wide tables are smooth.

## Scope

- `show_grid` takes `widths: &mut [f32]`; visible column range from the clip rect and cumulative widths; row number, leading spacer, visible columns `Column::exact`, trailing spacer; own resize handle writing to `widths`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] `grid_wide_scroll` p95 ≤ 8 ms at 200 columns; new `grid_wide_hscroll` ≤ 8 ms
- [ ] a test drags a column wider, scrolls it out and back, and finds the width kept
- [ ] arrow key to an off-screen column scrolls it into view (tested)
- [ ] UAT stays green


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

# T-08 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches `src/ui/grid.rs`, `src/ui/app/view.rs` (sole caller), `examples/perf_frames.rs` (AC names `grid_wide_hscroll`). No `Cargo.toml`, `lib.rs`/`mod.rs`, other module or threading change. No new traits, generics or types; helpers are private free fns. Gates: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (lib 1228 passed).

## Findings (non-blocking)

- `.kanban/architecture.md:881` — still lists `show_grid(.., widths: &[f32], ..)`; code has `&mut [f32]` as the card scope demands. Doc and code disagree. Overseer to update architecture.md to `widths: &mut [f32]` (card did right not to touch it).
- `src/ui/app/view.rs:636-644` — when `self.widths[index]` does not match the set's column count, the grid gets a per-frame `flat` vec; a drag in that state writes into the temporary and is lost next frame. Transient (until widths are resampled), and `show_grid` itself is correct. Worth one comment line, or note it for the card that owns width sampling.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
