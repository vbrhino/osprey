# Review brief F-14 — facet: architecture

You review ONE facet of card F-14. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want to filter rows of any result, so that I find the row I need in a big result.

## Scope

- Ctrl+F on a grid → filter box; non-matching rows hidden via a row index like the local sort, computed on a thread; `312 of 1 204 000`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] 1 000 000 rows filter in under 1 s release (perf scenario)
- [ ] clearing restores order and sort; copy and export follow the filter (tested)
- [ ] case-insensitive by default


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

# F-14 review — architecture (round 1)

Checks: `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass. Diff stays inside the files the card needs; no `Cargo.toml`/`lib.rs` change; channel is `std::sync::mpsc`; worker is a short-lived thread like sort/export.

Findings:

- src/ui/app/filter.rs:~180 (`sync_filter`: `let set = set.clone();`) — deep-copies the whole `ResultSet` (`text`, `ends`, `nulls` are plain `Vec`/`String`) on the UI thread, on every change of the filter text. At 1 000 000 rows x 10 columns that is a 100+ MB memcpy per keystroke, plus one more copy alive per overlapping thread. Sort pays this once per header click; the filter pays it per keystroke. Breaks "the UI never blocks" for the 1 M-row case the card targets (the perf example measures only `filter_rows`, not this clone).
- src/ui/app/filter.rs:~175 (`sync_filter`) — no debounce and no cancel: each keystroke spawns a new thread (each fanning out to up to 8 scan threads) while the superseded scans run to completion. Typing `invoice` over 1 M rows queues 7 full scans, then discards 6 answers. Wasteful; combined with the clone above it multiplies memory. Fix with the clone: either share the set without copying (e.g. `Arc`-held sets) or start a scan only after the text has been stable for a short moment, and let a stale scan stop early (shared `AtomicBool`/serial checked per chunk).
- src/ui/app/filter.rs:`Answer::holds` — compares tab, slot, sort and row count but not `query_id`. After a re-run that returns the same row count while the results area is not drawn (so `sync_filter` does not run), `order_in` can still apply an old row list to new rows used by copy/export/aggregate. Narrow, but the sort side guards this with `query_id`; keep `query_id` in the check.
- src/ui/app/filter.rs `live` / `wanted_filter`, src/ui/app/view.rs:~580 — the "sorted column of this slot" computation (`sorted_slot == Some((tab.id, slot))` then `tab.order` mapped to `(col, descending)`) is now written three times, and `sort.rs::sorted_of` is a fourth copy. One shared helper (taking `&Tab`, `sorted_slot`, `slot`) removes the drift risk.
- src/ui/app/filter.rs:`Asking::same_rows` — clones `self` and `other` (including both needle strings) to compare all-but-needle. Compare the fields directly.
- src/ui/app.rs `filter_box` — one box for the whole app, not per tab: its text keeps filtering whatever tab/result is selected next, which can surprise. Judgement call; acceptable if intended, but then it should be written down.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
