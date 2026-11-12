# Review brief T-10 — facet: architecture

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

# T-10 review — architecture, round 1

Findings:
- 43 files `src/**/*.rs-E` (~18.6k added lines, e.g. `src/ui/app/tabs.rs-E`, `src/ui/app/tests/tabs.rs-E`) are committed in 755f0e5 — BSD `sed -i ''` backup leftovers, not source. Nothing the card names; "nothing else changes" is violated, and the repo gains 43 duplicate stale copies of modules. Remove them from the commit (`git rm`), keep only the `.rs` edits.
- `src/ui/tabs.rs` `index_mut()` — public accessor beyond the four the card lists (`table`, `table_mut`, `key`, `index`). Needed by the existing callers (search.rs, view.rs), so acceptable; note only.

Checked, no finding:
- `Tab` has no `.table`/`.key`/`.index` field; grep finds no remaining field access.
- `TabSource` enum, accessors and `sync_table` demotion to `Free` are the minimal form; no extra traits or generics.
- `open_table`/`open_key`/`open_index` still focus an existing tab (same lookups via accessors).
- Only `ui/tabs.rs` and its `ui/app` callers/tests change; no Cargo.toml/lib.rs/mod.rs change; no threading change.
- `cargo clippy --all-targets -- -D warnings` clean.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
