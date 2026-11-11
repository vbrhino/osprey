# Review brief R-11 — facet: architecture

You review ONE facet of card R-11. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want the app to ask what an engine can do, so that a third engine never falls into the SQL Server branches.

## Scope

- `src/ui/link.rs`, `src/ui/app/**`, `src/ui/app.rs`: every `is_kv()` / `tab_is_kv()` call

## Out of scope

- Backend verbs (R-12)
- new behaviour

## Acceptance criteria

- [ ] `grep -rn 'is_kv' src` is empty; `Link::kind()` and an app helper `tab_caps() -> Caps` (the active tab's link kind, Mssql caps when no link) exist
- [ ] each former branch asks the matching cap (explain, ai, completion, palette, databases, catalog, table_tabs) or, where it sends an engine-specific command, matches on `Backend` in `ui/link.rs`
- [ ] behaviour unchanged: all existing tests pass by name and count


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

# R-11 review — architecture (r2)

No commit since r1 (HEAD fc32bc3, worktree clean); the diff is unchanged. Both r1 defects remain:

- src/ui/conn_tree.rs:188 — still `if !link.kind().caps().catalog` to pick KeyTree vs Explorer. Unfixed: a cap stands in for an engine-specific UI choice; Elasticsearch would get the KeyTree.
- src/ui/app/run.rs:338, src/ui/app/connection.rs:241 — still `Kind::Redis => kv, _ => sql`. Unfixed: wildcard sends SQL commands for any other engine; no compiler help for a third engine.

The r1 no-action notes stand.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
