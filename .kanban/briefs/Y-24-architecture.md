# Review brief Y-24 — facet: architecture

You review ONE facet of card Y-24. You do not fix anything; you do not commit.

## The card
## Story

As a user of a database with many schemas and thousands of tables, I want the tree to load all objects of a database at once and the filter to search all its schemas, so that I find a table without opening its branch first.

## Scope

- `Node::Contents { database }` and `children_query` for it: every table, view, procedure and function with schema, kind and row count, one query
- the explorer builds schemas, kinds and counts from that one answer; `Node::Schemas` and `Node::Objects` are no longer asked by the tree
- filter over the whole database; schemas with hits open with their count; hit highlighted
- no `Databases` header row under a profile; databases are the first level
- row count as weak text right of a table name (E2)

## Out of scope

- the kind level itself (Y-25)
- columns in the per-database load (stay lazy)
- Redis/ES trees

## Acceptance criteria

- [ ] live test: `Node::Contents` on the test database returns every table, view, procedure and function of every schema with the right kind, and the row count of a table with 3 rows is 3; a view's count is empty
- [ ] test: one database expand sends exactly one catalog command; opening schemas and kinds after that sends none
- [ ] kittest: filter `pay` with tables `dbo.EmployeePayslip`, `pay.PayRun`, `hr.Absence` loaded: `dbo` and `pay` show with `(1)`, `hr` is not drawn, the hits are drawn with the match highlighted; clearing the filter restores the tree as it was
- [ ] kittest: a profile's tree starts with its databases, no `Databases` row
- [ ] kittest: a table row shows its row count as weak text at the right (`1.3M`, `48.2k`, `0`), a view none
- [ ] Y-21 still holds: favourite schemas first, `Other schemas (n)`, `Hidden (n)`; a hit in a hidden schema shows under `Hidden (n)`
- [ ] query text: one statement, metadata views only (`sys.objects`, `sys.schemas`, `sys.partitions` with `index_id < 2`), no `dm_` view, no `COUNT(*)` on a user table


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
