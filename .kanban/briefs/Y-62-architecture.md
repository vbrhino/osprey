# Review brief Y-62 — facet: architecture

You review ONE facet of card Y-62. You do not fix anything; you do not commit.

## The card
## Story

As a user on a large production table, I want Osprey to warn me before a sort or filter that reads the whole table, so that one click does not start a minutes-long scan on a shared server.

## Scope

- index facts (`IndexLeads`) read once per table tab on the reading connection when it opens (the query in the design doc §5), row count from `DbObject.rows` else `row_count_query`
- pure `sql::slow::slow_reason` with the rules of the architecture section
- `run_table_query` asks `ConfirmKind::Slow` when there is a reason and the table is not in the session don't-ask set
- app setting `slow_rows` (default 1 000 000, 0 = off) in Preferences

## Out of scope

- typed SQL and free query tabs
- estimated plans (SHOWPLAN)
- index glyph in headers
- persisting don't-ask
- Redis / Elasticsearch

## Acceptance criteria

- [ ] unit (`slow_reason`): sort on a column no index leads → reason; sort on a leading column → none; `Like` on an indexed column → reason; one seekable AND-ed filter → none; columnstore → none; rows under threshold, unknown rows, threshold 0 → none
- [ ] kittest: a header click on a 2 000 000-row table with no index on the column shows the dialog; Cancel sends nothing; Run anyway sends the sort; with the checkbox the next sort on that table runs without asking
- [ ] kittest: a header click on a small table or an indexed column runs at once (no dialog)
- [ ] live (14330): on a seeded `guard.dbo.big` (2 000 000 rows, PK on id) the index facts list `id` only; sorting on `note` asks, on `id` does not
- [ ] index facts are one query per opened tab (counter), none per click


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
