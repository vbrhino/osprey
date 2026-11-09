# Review brief M-08 — facet: architecture

You review ONE facet of card M-08. You do not fix anything; you do not commit.

## The card
## Story

As a user, I want results to stream in while the query runs, batch by batch and result set by result set, so that the first rows of a huge query show up at once.

## Scope

- the `execute` function in `src/db/worker.rs`
- `tests/live.rs` with `#[ignore]` live-server tests

## Out of scope

- cancel
- PRINT/info messages
- rows-affected counts
- any change to the command loop beyond calling `execute`

## Acceptance criteria

- [ ] each batch from `split_batches` runs via `simple_query`; a `Metadata` item starts a new set: pending rows of the previous set are flushed first, then `ResultStarted { set_index }` (0, 1, … across all batches)
- [ ] rows are written with `write_cell` into the `Batcher` (2 000 rows / 50 ms) and sent as `Rows`; the rest is flushed at the end of each set
- [ ] `QueryDone { total_rows, elapsed }` after the last batch; an error stops the remaining batches and sends `QueryFailed` with the server message; `CapacityError` → `QueryFailed { message: "result too large" }`
- [ ] `ColumnMeta.type_name` is `format!("{:?}", column.column_type())`
- [ ] `tests/live.rs` (ignored, needs `MSSQL_TEST_PASSWORD`, sa@localhost:1433, trust_cert): two result sets in one batch; 100 000 rows arrive in more than one `Rows` chunk; a NULL reads `None`; an error in batch 2 of 3 yields `QueryFailed` and no `QueryDone`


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
