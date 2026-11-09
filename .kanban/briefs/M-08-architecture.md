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

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# M-08 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/db/worker.rs` (execute + private helpers) and `tests/live.rs`. No `Cargo.toml`/`lib.rs`/`mod.rs`/protocol change; command loop untouched; public signatures unchanged. DB thread owns the client, channels stay `std::sync::mpsc`, UI never blocks. `cargo fmt --check`, `clippy -D warnings`, `cargo test` pass (live tests ignored, not run).

## Findings

- `src/db/worker.rs:215` / `src/db/worker.rs:321` — the `Batcher` outlives its batch: `run_batch` returns at the end of the stream without flushing, so the tail (< 2 000 rows, and any rows younger than 50 ms) of a batch's last set is only sent when the *next* batch's first `Metadata` arrives, or after the whole script (`execute`'s final flush). `SELECT TOP 10 … GO WAITFOR DELAY '00:01:00'` or `… GO UPDATE big_table …` keeps those 10 rows off screen until the later batch finishes. Violates the AC "the rest is flushed at the end of each set" (a set ends no later than its batch) and the data-flow goal "first rows reach the screen fast". Fix: flush and send the batcher at the end of `run_batch` (and on its error path), so the batcher is local to `run_batch`.
- `src/db/worker.rs:255-263` — follows from the above: carrying `&mut Option<Batcher>` and `&mut usize` across batches (7-parameter `run_batch`, `set_index` advanced only when a previous batcher exists) is state threading the spec does not need. With a per-batch batcher, `run_batch` needs only a running "next set index" counter; `execute`'s trailing flush then shrinks to nothing. Not a separate defect; resolve together with the first finding.

VERDICT: rework

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
