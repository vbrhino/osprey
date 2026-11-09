# M-03 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches only `src/model/result.rs` (294 +). No `Cargo.toml`, `lib.rs`, `mod.rs` or other module changes. Public items (`ColumnMeta`, `CapacityError`, `ResultSet` with `new`/`columns`/`row_count`/`push_cell`/`cell`/`append`/`text_bytes`) and private fields (`columns`, `text`, `ends: Vec<u32>`, `nulls: Vec<u64>`) match `architecture.md` exactly, derives included. No threading surface in this card. No extra traits, generics or abstractions. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` are green (5 passed, 1 ignored).

## Findings (non-blocking)

- `src/model/result.rs:259-294`: a 4 GiB `#[ignore]` test was added, though the card lists "a test that actually fills 4 GiB" as out of scope. It never runs in the suite, so no running test covers the `CapacityError` criterion. This adds code the card did not ask for, and a reader may think the criterion is covered. Either drop it, or keep it and say in the card log that the criterion is checked only by `--ignored`.
- `src/model/result.rs:82`: `append` does not check its documented precondition "same column count". A `Batcher` built with the wrong `columns` would shift every later cell into the wrong row and column without any error. A `debug_assert_eq!(self.columns.len(), other.columns.len())` costs nothing in release.
- `src/model/result.rs:95-99`: `append` tests every incoming cell's NULL bit one at a time, about 10 M checks for the M-14 target of 1 M × 10. This is correct and cheap enough for < 1 s, so it is not a defect. Note it here in case M-14 profiling points at it: a word-wise shift would remove the loop.

VERDICT: accept
KANBAN-DONE M-03
