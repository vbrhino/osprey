# Review brief P-14 — facet: code-guidelines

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

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# P-14 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]`, no dead code found.

Findings (all minor, none a defect):

- src/ui/app.rs `show_results`: `let flat = vec![MIN_SAMPLED_WIDTH; ..]` allocates every frame; before, it was only built when `widths[index]` was empty. Build it only in that branch (e.g. `let flat; let widths = if empty { flat = vec![..]; &flat } else { .. }`) — per-frame hot path.
- src/ui/app.rs `copy_set`: `String::from_utf8_lossy(&out).into_owned()` copies the whole buffer (up to 100 000 rows) even when valid; `String::from_utf8(out)` reuses it (fall back to lossy only on `Err`).
- src/ui/app.rs `show_cell_viewer`: `columns()[cell.col].name.clone()` clones the column name every frame the viewer is open; borrowing needs the `self.cell[index] = None` reset moved after the panel, otherwise acceptable.
- src/ui/app.rs `copy_set`: early `return Err(..)` inside a `.map` closure, then a 3-arm `match` on the `Option<Result>`; a plain `let Some(set) = .. else { return }` + `if rows > MAX { self.copy_error = ..; return }` reads flatter.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
