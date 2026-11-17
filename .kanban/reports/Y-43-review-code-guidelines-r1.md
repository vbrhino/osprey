# Y-43 review — code-guidelines (r1)

`cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean. No `#[allow]`, no dead code found. I did not run `cargo test`.

## Findings

1. src/ui/key_tree.rs:~443 — `only_hashes(scans, prefix)` runs in `show_node` on every frame for every visible folder header. It calls `source()` (iterates all scans via `covering`), then walks every loaded key under the prefix. For an all-hash folder `under.all(..)` never short-circuits, so one frame costs O(loaded keys) per visible folder (up to ~100k keys). egui repaints continuously on hover or scroll. Move the check inside the `context_menu` closure, which runs only while the menu is open, and keep the header cheap. Hot path.

2. src/ui/key_tree.rs:~196 vs ~490 — `folder_keys` and `only_hashes` repeat the same `source(..)` + `Loaded::Ready` + `starts_with(prefix)` filter. Factor one iterator helper, e.g. `fn under<'a>(scans, prefix) -> impl Iterator<Item=&'a Item>`. `only_hashes` and `folder_keys` then share one definition of "the keys of this folder", so they cannot drift.

3. src/kv/reply.rs:~740 (`folder_table`) — `let cut = cut[row];` shadows the `cut: Vec<bool>` it indexes, inside the loop that uses it. Rename the per-row value (`row_cut`) or the vec (`cut_rows`).

4. src/kv/reply.rs:~724-745 (`folder_table`) — per-cell `fields.iter().find(..)` with `names.contains(..)` for the union. Cost is O(rows × cols × fields), about 200 × 100 × 100 = 2M comparisons at the caps. It is bounded, so only a nit. A `HashMap<&str, Option<&Value>>` per hash, or one `IndexMap`, would make it linear. `text_of(&pair[0])` also allocates a `String` per field; `names.push(name.clone())` clones it again. Borrow where the reply allows.

5. src/ui/app/panels.rs:~362 (`open_folder_tab`) — `keys.into_iter().take(FOLDER_KEYS).collect()` copies a `Vec` that is cut at the same bound in `read_folder` (worker) and by `FolderTab`'s docs. This is double truncation with `FOLDER_KEYS` imported into the UI just for it. `keys.truncate(FOLDER_KEYS)` after taking `total` avoids the second `Vec`.

6. src/ui/app/panels.rs:~368 (`open_folder_tab`) — when a tab for the folder already exists, `Tabs::open_folder` is documented to keep the rows it read, yet `read_folder` is called unconditionally. It re-reads with the old `keys` and calls `clear_results()`, which discards them. Either skip the read on reuse, or fix the docs and refresh the keys. Doc and behaviour disagree.

7. src/ui/key_tree.rs tests (~607) — `_ => None` in `tables()` hides future `KeyTreeAction` variants. The neighbouring `opened()` matches variants explicitly. Match `Open | Send` explicitly for consistency.

## Notes (no action)

- `end_folder` duplicates the `Ended` mapping of the other readers (worker.rs ~322, ~350, ~372, ~711). A shared helper could replace them. Only worth doing if it is cheap.
- The reorder of the `use super::{..}` blocks in reply.rs tests is churn, not a defect.

VERDICT: rework

KANBAN-DONE Y-43
