# Y-52 — implement r2

Round 2 answers the r1 reviews: test-coverage said **rework** (4 findings), architecture and code-guidelines **accept** with two nits. Branch `kanban/Y-52`, commits `0393028` (tests) and `f05e202` (`Bar::builds`).

## What changed

Only `src/ui/tabs.rs` — no production behaviour changed, one counter field added.

| finding (seat) | what landed |
|---|---|
| 1. tab-side invalidation untested (test-coverage) | new `the_bar_lists_the_folders_of_the_tabs_it_holds` — a tab rebound `Some(PROFILE) → Some(THIRD)` with the tab count unchanged (the real path `connection.rs:266` writes `tabs.active().profile_id`), then a tab opened onto `No connection`; the folder row follows on the next frame. |
| 2. the `count` half of `profiles_are_new` untested (test-coverage) | new `the_bar_notices_the_connections_the_saved_list_gained` — the saved list grows at the **same** revision: the tab of the new connection moves out of `No connection` into folder `B`. `count` is kept (a writer of `app.profiles` that skips the revision bump is expected: `count` is the guard Y-51's `Listing` leans on too) and is now pinned. |
| 3. folder order and dedup on the new index-based path (test-coverage) | new `one_folder_is_one_row_in_the_order_the_tree_lists_them` — tabs on `PROFILE`+`OTHER` (both folder A), `THIRD` (B) and `FOLDERLESS`: exactly one row for A and for B, and the rows in tree order `(no folder) < A < B`. |
| 4. no guard that an idle frame does not rebuild (test-coverage) | `Bar` gains `builds: u64` (same shape as Y-51's `Listing::builds`) and the test `an_idle_frame_builds_the_bars_lookups_once`: the first frame builds once, two idle frames build nothing, a tab opened builds once more. The r1 shape of this test (clear `by_id`/`folders`, assert still empty) did **not** catch the guard being removed — with the guard gone the map is still not rebuilt because of the `profiles_are_new` sub-guard, so it stayed empty and passed; the counter does catch it (checked). |
| blank line before the `dots` doc comment deleted (architecture, code-guidelines) | restored. |

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — 2 016 lib tests (was 2 012) plus the integration suites, all green.

`--test uat -- --ignored --test-threads=1` (with the scratch-server prefix) → 15 passed. The card touches no query and r2 changes no query path; the live SQL suite was green in r1 (108 passed) and was not re-run.

Perf re-checked after the counter, `cargo run --release --example perf_load`: `idle_1k_profiles_50_tabs` (50 tabs, 1 000 saved connections) median 0.29 / p95 0.42 – 0.43 / max 0.50 – 0.70 ms, `over: false` — acceptance p95 ≤ 1 ms met. At 50 000 saved connections: 0.64 / 0.71 / 0.75.

## Each new test fails on the bug it names (mutation, each reverted after)

| mutation | red test |
|---|---|
| `bound` element compare dropped (length only) | `the_bar_lists_the_folders_of_the_tabs_it_holds` |
| `profiles_are_new = self.revision != revision` (drop `count`) | `the_bar_notices_the_connections_the_saved_list_gained` |
| `folders.dedup_by(…)` removed | `one_folder_is_one_row_in_the_order_the_tree_lists_them` |
| `folders.sort_by_key(…)` removed | `one_folder_is_one_row_in_the_order_the_tree_lists_them` |
| the `if !profiles_are_new && !tabs_are_new { return; }` guard removed | `an_idle_frame_builds_the_bars_lookups_once` |

Still standing from r1: `profiles_are_new = false` → `the_bar_lists_the_folders_of_the_connections_it_is_shown`; naive `unbound` → `a_tab_bound_to_a_connection_the_app_no_longer_has_is_a_tab_of_no_connection`; `tabs_are_new = false` → the Y-22 `closing_the_last_tab_of_a_folder_drops_its_label`.

## Left open

- `Bar.builds` is written in production and read only by the idle-frame test — the same shape Y-51 shipped (`Listing::builds`). Drop it if the board wants no counters in the tree.
- `.kanban/architecture.md` §"Tab bar" still shows `TabOwner { folder: String, … }` and `show_bar(…, owner_of: impl Fn(Option<i64>) -> Option<TabOwner>)`; the card replaces that with `TabOwner<'a>` borrowing and `show_bar(…, Owners { profiles, revision })`. The architecture file is outside this card's boundaries — overseer folds it in.
- The rows stay fresh through `reload_profiles` bumping `profiles_revision`, with `count` as the second guard. A writer of `app.profiles` that changes the list in place without a bump (a rename or a folder move at the same length) is not caught — same seam Y-51 leans on.
- Row 2 (the environment pills of the shown folder) still walks the tabs every frame: O(6 × tabs), no allocation. Not in the card's scope.
- `show_bar` still allocates one `Vec<Option<TabOwner>>` per frame (no `String`s); both r1 reviewers judged it within scope.
- `tabs::folder_label` still duplicates `profiles::folder_label`; `examples/perf_core.rs`'s release-only sort test untouched (can fail in a debug build).

KANBAN-DONE Y-52
