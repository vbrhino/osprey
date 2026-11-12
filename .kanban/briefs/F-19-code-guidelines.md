# Review brief F-19 — facet: code-guidelines

You review ONE facet of card F-19. You do not fix anything; you do not commit.

## The card
## Story

As a developer, I want a table's columns, indexes, keys and size in one view, so that I understand a table without scripting it.

## Scope

- table tab gets a Details view: columns (type, nullable, default, identity), indexes (keys, includes, unique, filter), FKs in/out, triggers, row count, data/index MB

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] a composite FK shows all column pairs; included columns apart from keys
- [ ] size falls back to row count without `VIEW DATABASE STATE`
- [ ] loads once per open; live test on demo_shop.sales.orders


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

# F-19 review — code-guidelines, round 1

fmt, clippy `-D warnings` and `cargo test -q` are clean.

## Findings

- src/ui/app/details.rs:11-16 + src/ui/app/view.rs:503-507 — `load_details` only returns early for `Loading` and `Ready`, and `Failed` is deliberately asked for again. It runs every frame while the Details tab is shown. A failed answer (`Failed`) is re-requested on the next frame: `Loading` -> `TableDetailsFailed` -> `Failed` -> re-ask, without end. Each cycle sends a command to the DB thread and runs the full catalog query set, and each event wakes a repaint. A permanent error (not found, no permission) becomes a tight request loop. Fix: retry only on an explicit user action (or on tab re-entry), not per frame; no test covers the `Failed` path.
- src/db/catalog.rs:`table_details` — `size` is computed with `?` on the permission check and the size query. Size is the only part that must degrade; an error in `HAS_PERMS_BY_NAME`/`dm_db_partition_stats` fails the whole view instead of falling back to the row count. Minor, same defect class as the fallback criterion.
- src/ui/details_view.rs:`Details` lives in the view module, but `Tab` (tabs.rs) and the app layer depend on it — a state type in a draw module. Taste only; no action required.

## Not findings
- No `#[allow]`, no dead code, borrowing is idiomatic (`&[ForeignKey]`, `&str`).

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
