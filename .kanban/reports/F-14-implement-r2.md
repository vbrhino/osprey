# F-14 implement r2 (rework of the architecture and test-coverage findings, code-guidelines nits)

## Changed
- `src/model/filter.rs`: `filter_rows` takes `cancel: &AtomicBool` (checked every 4 096 rows); a panicked scan thread now propagates (`resume_unwind`) instead of yielding no rows. New tests: non-ASCII/ASCII mix, base clamping, threaded path with a reversed base and non-ASCII cells, cancel; comment fixed (accents do not fold).
- `src/ui/app/filter.rs`: 150 ms debounce (one scan per typed word); superseded thread is cancelled; `Rows` (Copy key) + `Asking{rows, needle}` compared field-wise, no per-frame allocation; filter dropped when the tab's query id changes; box drawn only on a set; `map_or_else`.
- `src/ui/app/sort.rs`: `local_sort` helper, used by `order_of`, `sorted_of`, filter and `view.rs` (four copies removed).
- `src/ui/app.rs`: `filter_wait`, `filter_cancel`; doc says the box is app-wide by intent.
- `src/ui/app/view.rs`: uses `local_sort`.
- `examples/perf_core.rs`: filter scenario errors when it keeps 0 or all rows; now 221 ms median release (1M rows, budget 1 000 ms).
- `src/ui/app/tests/filter.rs`: + grouped count and `…` placeholder, emptying text, close button, final-text/stale, no filter while streaming, Ctrl+F only on a set and keeps text, cell viewer under filter, sort arrow while filtered.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green (1153 lib tests).

## Open
- The set is still deep-cloned on the UI thread when a scan starts (as local sort does); the debounce limits it to one per typed word. Sharing it needs `Arc` sets in `Tab`, outside this card's boundaries.
- Box is app-wide, not per tab (documented in `app.rs`).

KANBAN-DONE F-14
