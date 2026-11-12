# Review brief F-15 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# F-15 review — code-guidelines (r1)

fmt, clippy -D warnings, cargo test: clean.

Findings:
- src/ui/app/messages.rs:41 — `show_messages` calls `parse_statistics` on every egui frame (repaint), re-allocating a `String` per table and re-scanning all lines up to 1 MiB; `file_messages` (l.28) already parses once and discards the result — parse once, store `Option<StatsSummary>` on the tab next to `messages` — avoids per-frame work on a hot path.
- src/sql/statistics.rs:76 — `counter` collects digits into a `String` just to parse it — parse the digit prefix as a `&str` slice (`text[start..].split(|c: char| !c.is_ascii_digit()).next()`, or `trim_start_matches`-based) — needless allocation per counter (up to 4 per message).
- src/sql/statistics.rs:50 — `found` flag duplicates state already in `summary` (`tables` non-empty or time seen) and the `if let … else if let` chain is a two-arm match in disguise — fold into one `match` on a small enum or return from the parsed counts — minor, taste.
- src/ui/app/tests/gate.rs:126 — existing assertion `texts(..).is_empty()` ("no connection: no bar") weakened to a name check — unrelated test edit; not needed if the bar still draws nothing without a connection (only the `mssql` guard was added) — confirm the original assertion fails for a real reason, else restore it.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
