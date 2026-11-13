# Y-13 implement r1

Changed (commit 00377a1):
- `src/model/result.rs`: `MATCH_START`=U+E000, `MATCH_END`=U+E001
- `src/es/index_query.rs`: request tags from the constants
- `src/es/reply.rs`: `marks` detection looks for raw char and `` (case-insensitive); data cells strip both chars; test `data_cells_drop_the_match_markers`
- `src/model/copy_as.rs`, `src/ui/grid.rs`, `src/ui/app/tests/export.rs`: tests/uses follow the constants
- `tests/live_es.rs`: keyword field (`city: Gent`) and text field (`Klant` word) marked-range tests

Verification: `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green (1555 unit tests pass).
Live ES (`live_es`, --ignored): 19 passed.

Open: nothing.

KANBAN-DONE Y-13
