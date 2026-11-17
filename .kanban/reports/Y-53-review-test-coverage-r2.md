# Y-53 review — test-coverage (r2)

Re-review of r1 findings. Mutations run in a scratch copy of HEAD; project files untouched. `cargo test frame_alloc`: 3 passed.

| r1 | status |
|---|---|
| 1 bar clone not caught | fixed — `the_bar_takes_no_block_for_the_connection_it_names` pins `BAR_BLOCKS` (705, cost 700). Mutation: `server` `.to_owned()` re-added → 710 blocks, test FAILS. |
| 2 per-listed-link clone in the tree | fixed — `the_panel_takes_no_block_per_connection_row_it_draws` compares 20 vs 22 listed rows against `EXTRA * ROW_BLOCKS`. Mutation: owned copy of `current_db` in `show_profile` → 880 over pinned 425, test FAILS. |
| 3 no absolute bound | fixed — pinned per-row and per-bar ceilings; the differential test (`wide == narrow`) still covers the hidden-link / compare-window / `show_panels` map regressions. |
| 4 allocator scope / brittleness | accepted — counting is per-thread, reset by `start()`, warm-up frames precede the count. |
| 5 `shown()` early return | not raised again; unchanged code. |
| 6 confirm-writes label | exempt (`show*`). |
| 7 perf AC | fixed — `.kanban-out/Y-53-implement-r2.md` records `perf_load` with 50 links: p95 0.51 ms ≤ 1 ms. |

No new defect from the fix. Note only (not a defect): the pins sit 5 blocks above today's cost, so a legitimate change to the pill, health widget or row layout will trip them and need a re-pin; the failure message names the pinned value and the measured one.

VERDICT: accept

KANBAN-DONE Y-53
