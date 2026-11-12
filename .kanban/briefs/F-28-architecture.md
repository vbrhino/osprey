# Review brief F-28 — facet: architecture

You review ONE facet of card F-28. You do not fix anything; you do not commit.

## The card
## Story

As an Elasticsearch user, I want an index's settings, mapping, aliases and size in one view, so that I understand an index without five requests.

## Scope

- index tab → Details: settings (shards, replicas, refresh), mapping as field table (type, analyzer, index, doc_values, dotted multi-fields), aliases with filters, docs and store size

## Out of scope

- anything the acceptance criteria do not name

## Acceptance criteria

- [ ] nested and multi-fields show with dotted paths (fixture)
- [ ] sizes human-readable
- [ ] works on a read-only profile; live test on 19200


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

# F-28 review — architecture, round 1

Checked: `git diff build...HEAD` (9 files), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean.

Findings:
- src/ui/app/index_details.rs:96-130 — two consecutive `impl App` blocks — merge into one — cosmetic only.
- src/ui/app/index_details.rs:63 — `apply` scans all entries to match a query id — fine at this size; no action.
- src/es/worker.rs:302 — `index_details` sends 4 GETs sequentially on the worker thread; blocks only the ES worker, never the UI — within threading rules.

Placement/threading: DB thread (ES worker) owns the client; UI asks via `EsCommand::IndexDetails` over `std::sync::mpsc`, answers filed by query id (`1<<62`, disjoint from tab ids and `search.rs` `1<<63`). Only GET endpoints (`_settings`, `_mapping`, `_alias`, `_cat`) — all on the read-only allow list. No other module, `Cargo.toml` or `lib.rs` touched; `es/mod.rs` change is the one line needed. No over-engineering: reuses `ResultSet`/`Event`, one store struct.

VERDICT: accept


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
