# Review brief T-10 — facet: code-guidelines

You review ONE facet of card T-10. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want a tab to say what it shows in one field, so that a tab cannot be two kinds at once.

## Scope

- `enum TabSource { Free, Table(TableQuery), Key(String), Index(IndexQuery) }`; `Tab.source` replaces three fields; accessors `table()`, `table_mut()`, `key()`, `index()`

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] no `.table`, `.key` or `.index` field on `Tab`
- [ ] opening the same table, key or index twice still focuses the existing tab (existing tests)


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

# T-10 review — code-guidelines (r1)

fmt, clippy `-D warnings`, tests: all pass.

Findings:
- `src/ui/app/**/*.rs-E` (42 files, ~18k added lines) — `sed -i ''` backup files committed in 755f0e5 (`git ls-files | grep -- '-E$'`) — pure repo pollution: duplicate pre-change sources, diff unreviewable. Remove with `git rm` (and consider ignoring `*-E`).
- `src/ui/app/run.rs:438-441` — `sort_table_tab` clones the whole `TableQuery`, mutates it, then rebuilds `TabSource::Table(table)` — the new `table_mut()` makes this a borrow: `let Some(table) = self.tabs.active().table_mut() else { return }; table.cycle_order(column);`. Needless allocation + the only new direct `TabSource` construction outside tabs.rs/tests, so it also drops the new `use crate::ui::tabs::TabSource` import in run.rs.
- `src/ui/app/view.rs:611-620` — `Clear` arm uses two `if let` (`table_mut`, `index_mut`) on a now-exclusive enum; a `match &mut tab.source` (as done in the `Remove` arm just above) is the idiomatic, consistent form. Taste-level.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
