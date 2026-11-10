# Review brief P-14 — facet: architecture

You review ONE facet of card P-14. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want to export a result set to a file, copy it, and see a selected cell in a viewer, so that results leave the app in the shape I need.

## Scope

- `src/ui/app.rs`: results toolbar, export thread, cell viewer panel, tests

## Out of scope

- pinning (P-24)

## Acceptance criteria

- [ ] the results toolbar has `Export ▾` (one entry per `Format`) and `Copy ▾` (one per format, whole set)
- [ ] export: `rfd::FileDialog` save dialog with the format's extension and a name `result-<n>.<ext>`; the write runs on a thread with a clone of the set; the status shows `exporting…` then `exported N rows to <file>` or the error
- [ ] copy: writes the whole set in the chosen format to the clipboard; above 100 000 rows it asks to export instead
- [ ] a selected cell shows in a bottom panel via `show_cell` (resizable, closable)
- [ ] INSERT exports name the table `[dbo].[export]` unless the SQL is a single `SELECT … FROM x`, then `x` (best effort, tested)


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

# P-14 review — architecture (round 1)

Scope: `git diff build...HEAD` touches only `src/ui/app.rs`. fmt, clippy `-D warnings` and tests pass. Signatures used (`Format::ALL/label/extension`, `export`, `show_cell`, `show_grid`) match `architecture.md`. Export thread holds a set clone, channel is `std::sync::mpsc`, no new dependency, no other module changed.

Findings:

- src/ui/app.rs:~977 (`copy_error`) — never cleared when a new query starts (`start_query` clears `cell`, `widths`, not `copy_error`); "N rows is more than the clipboard takes" keeps showing in red under the next, unrelated result — misleading status. Clear it where `cell.clear()` is.
- src/ui/app.rs:~887 (`write_export`) — a second export started while the first runs overwrites `Export::Running`; the first thread's `Done` then flips the status to "exported …" while the second still writes, and the last finisher wins, not the last asked. Low impact, but the status can claim a finished export while one runs. Guard with `if matches!(self.export, Some(Export::Running)) { return }` or accept and note.
- src/ui/app.rs:~893 (export thread) — `if sender.send(..).is_err() { return; } ctx.request_repaint();` is a roundabout early return; `let _ = sender.send(..); ctx.request_repaint();` is simpler. Taste only.
- src/ui/app.rs:~868 (`start_export`) — `rfd::FileDialog::save_file()` is the blocking variant, so the UI thread stops while the dialog is open. Matches the card text and is what macOS wants on the main thread; no change needed unless the "UI never blocks" rule is read strictly.
- src/ui/app.rs `insert_table` — `SELECT * FROM a, b` (comma join) names `a`; the card marks this best effort and tests the listed shapes, so not a defect.

No over-engineering found: one small `Export` enum, one channel, helper fns are private and each used.

VERDICT: accept

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
