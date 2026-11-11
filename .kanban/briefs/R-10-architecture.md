# Review brief R-10 — facet: architecture

You review ONE facet of card R-10. You do not fix anything; you do not commit.

## The card
## Story

As the developer, I want every engine difference answered by the engine kind, so that adding an engine is a compiler-guided change instead of a hunt for `is_kv` branches.

## Scope

- new `src/engine/mod.rs` (+ `pub mod engine;` in `lib.rs`)
- `store/profiles.rs` re-exports `Kind`
- `ui/run_gate.rs`: `decide(kind, …)` replaces `decide` and `decide_kv`; its callers

## Out of scope

- replacing `is_kv` call sites (R-11)
- the Elastic variant (R-18)
- Backend changes (R-12)

## Acceptance criteria

- [ ] `engine::Kind { Mssql, Redis }` with `ALL`, `label`, `parse`, `display`, `caps`, `default_port`, `check_read_only` as in the architecture (Elastic comes in R-18); `store::profiles::Kind` is a re-export, every existing use compiles unchanged
- [ ] `caps()`: Mssql all true; Redis all false (table tested)
- [ ] `check_read_only`: Mssql = `sql::readonly::check_read_only`; Redis = every non-empty line parsed with `kv::command::parse_line` and checked with `kv::readonly::check_read_only`, a parse error counts as a write
- [ ] `run_gate::decide(kind, script, read_only, override_on, confirm_writes)`; `decide_kv` is gone; the existing `decide`/`decide_kv` tests pass on the new signature
- [ ] the profile form's port default uses `Kind::default_port` (no `Kind::` match left in `ui/profiles.rs` for ports)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
