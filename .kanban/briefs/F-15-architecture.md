# Review brief F-15 — facet: architecture

You review ONE facet of card F-15. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want logical reads and CPU per table after a run, so that tuning shows its effect.

## Scope

- editor toggle `IO/Time`: sends `SET STATISTICS IO, TIME ON` with the run; info messages parsed into a per-statement table with totals

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a two-table join shows two rows plus totals (parser tested on English messages)
- [ ] raw messages stay available; non-English messages fall back to raw text
- [ ] toggle off sends no `SET`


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

# F-15 review — architecture, round 1

Checked: `git diff build...HEAD` (one commit, c41c3e4). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green.
Threading holds: the DB thread collects `Info` messages and sends one `Event::Messages` over the existing mpsc uplink; the UI only parses and draws. No `Cargo.toml`, `lib.rs` or other-module change beyond the new `sql::statistics` and `ui::app::messages` modules and their `mod` lines.

## Findings

- src/ui/app/messages.rs:11-18, src/ui/app/run.rs:390-398, src/db/worker.rs:1033-1060 — `STATISTICS OFF` is a text suffix on the script, so it runs only if every batch succeeds. A failed or cancelled batch `break`s out of the batch loop and the suffix is never sent. The session keeps `STATISTICS IO, TIME ON`, so the next run with the toggle off still gets statistics messages. That breaks "toggle off sends no SET" in effect and leaks session state. The worker already has the right mechanism: the plan request is turned on before the batches and turned off after them, also after a failure (`Plans::request()` on/off at worker.rs ~1010-1075). Put the statistics `ON`/`OFF` there, driven by a flag on the `Execute` path, instead of splicing `GO`-separated SQL in the UI. Why it matters: the DB thread owns session state, and the UI should not emulate it with string concatenation.
- src/ui/app/run.rs:390-398 — `with_statistics` is an `if/else if` chain with the Elastic `with_profile` branch. It works only because the two kinds are mutually exclusive. It also replaces `sql` after `session_set.apply(&sql)` and `record`, so history and the `SET` tracker see the unwrapped text. This is fine today, but the three-way choice on kind is easy to break. It disappears if the first finding is fixed in the worker.
- src/db/worker.rs:1166-1176, 1180-1182 — `Collected` is introduced to carry `xml`, `messages` and `bytes`. The `bytes` field and the `MESSAGES_LIMIT` (1 MiB) cap are not in the card. They are small and defensible, but `Collected` and the cap add a new abstraction for a card that only needs a `Vec<String>`. Optional: drop the cap, or keep it and name it in the card.
- src/ui/app/view.rs:243-245, src/db/worker.rs:1103-1114 — every query now returns `Event::Messages` and a Messages tab for any `PRINT` or info message, with the toggle off. The card names only the IO/Time summary. Raw-message availability is an acceptance criterion, so this is acceptable. Note it as scope growth, not a defect.

## Not findings

- `ResultsTab::Messages` and the `set_of`/`slot_index` arms are consistent with the existing `Plan`/`Details` arms.
- `parse_statistics`, `StatsSummary` and `TableIo` are plain structs and free functions, with no trait or generic. `.kanban/architecture.md` lists no signatures for this card, so none can be violated.
- The gate test change (tests/gate.rs:123-127) is needed because the editor bar now draws for MSSQL without a connection.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
