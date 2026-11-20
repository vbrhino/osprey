# Y-61 review — test-coverage (r2)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `cargo test -q`: 2069 passed, 0 failed.

## r1 findings

| # | Status | Evidence |
|---|---|---|
| 1 Shift+Enter direction | fixed | `enter_walks…` now 3 hits; sequence 1→2→3→1 then Shift: 3, 2. Wrong direction or ignored Shift fails. |
| 2 hit→no-hit keeps light | fixed | `a_query_that_stops_hitting_lets_go_of_the_row…`: `paa5` then `z`, asserts NO_MATCH, row not lit, no marks. |
| 3 Backspace / empty-query keys | fixed | `backspace_shortens_the_query…` (1/1 → 1/3 → empty ends search) and `esc_and_backspace_are_taken_only_while_a_search_runs` (checks events left over). |
| 4 Enter does not re-rank | fixed | the counter test sends Enter and Shift+Enter, `ranks` still 2. |
| 5 p95 | fixed (accepted form) | `frame_alloc.rs` test: a frame drawing a search over 10 000 tables costs ≤ 400 blocks over the idle one. Catches per-hit rebuilds per frame. It is an allocation budget, not a time p95; acceptable as the tree-budget proxy next to the existing alloc tests. |
| 6 `loaded_objects` order | fixed | code now moves current to front and keeps server order for the rest; test with A,B,C,D (D unexpanded): `B,A,C`, `None`, unknown current. |
| 7 active fallback, non-object tree | fixed | blank-space click test searches the active tab's connection; Redis tree test starts no search. |
| 8 tooltip, explorer filter box | fixed | hover test asserts `type to find`; typing in the object filter box filters rows and starts no search. |
| 9 `dbo.` / `.paa` | fixed | `a_half_typed_qualified_name_hits_the_schema_or_the_name`: ranking and spans. |
| 10 editor test isolation | fixed | the editor test now asserts the editor text holds `paa5`. The guard is isolated by the filter-box tests. |

## New defects from the fixes

None found.

VERDICT: accept

KANBAN-DONE Y-61
