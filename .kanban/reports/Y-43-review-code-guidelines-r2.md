# Y-43 review — code-guidelines (r2)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are clean (1951 passed).

## r1 findings

1. Per-frame `only_hashes` — fixed. `show_level` computes `hash_folders` once per cut, and `show_node` reads a set. The set is cleared with `listed` (`store`) and in `reset`, so it cannot go stale.
2. Duplicated filter — fixed. `under()` backs both `folder_keys` and `only_hashes`.
3. `cut` shadowing — fixed (`row_cut`).
4. `folder_table` lookups — fixed. A `HashSet` for the name union and a per-row `HashMap` for the cells, borrowing `&str`. The one `String` per field in `text_of` remains; it is bounded and not worth a rework.
5. Double truncation — fixed. `keys.truncate(FOLDER_KEYS)` after taking `total`. The worker cuts once more through `folder_batches`, a deliberate guard that the new test pins.
6. Docs against behaviour on tab reuse — fixed. `open_folder` puts the tab over with the new keys and count, and the doc says so. A test covers it.
7. Explicit match in `tables()` — fixed.

## New code introduced by the fixes

- `carry_on` and `folder_batches` are small and correct. `&keys[..replies.len()]` in `read_folder` is in bounds, since replies never exceed the capped keys.
- No new defects found.

VERDICT: accept

KANBAN-DONE Y-43
