# R-22 — implement report (round 2)

Only `src/ui/explorer.rs` touched. Round-2 work is in commits `0cb411b` (review round 1: no pointer vec per frame, filter keeps its own pass) and `474a76b` (open row counted at the height its columns take; windowed paths covered by tests). Verified on HEAD `8a64c3b` (after merge of `build`); nothing left uncommitted.

## Changes against the review findings

- Objects branch indexes `items` directly when no filter is set; collects only while filtering (architecture + guidelines minor findings).
- `show_rows` accounts for the extra height of open rows (equal-height limit from round 1).
- Tests added for the windowed paths: long object list (top and end), filter on a long list, long column list, windowed starred list; sibling rows survive opening a nested node (test-coverage findings 1–5).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy clean, `912 passed; 0 failed; 5 ignored` (unit) + integration 2 + 6 + 10 passed.

## perf_frames — `PERF_ONLY=explorer_10k cargo run --release --example perf_frames`

before (round 1 measurement on this branch before the change; card baseline p95 20,5 ms):

```
scenario                 n runs  median_ms     p95_ms     max_ms  budget_ms  over
explorer_10k         10000   30       27.3       30.4       31.0        4.0  OVER
```

after (HEAD, this session):

```
scenario                 n runs  median_ms     p95_ms     max_ms  budget_ms  over
explorer_10k         10000   30        0.2        0.2        0.2        4.0  ok
```

(p95 0,16 ms vs budget 4 ms.)

## Left open

- None blocking. Databases and schemas lists are still drawn in full (bounded by the server).

KANBAN-DONE R-22
