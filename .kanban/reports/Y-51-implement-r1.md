# Y-51 — implement r1

Branch `kanban/Y-51`, commits `fe104c8` (panel) and `9da2f2c` (tests).

## What changed

**`src/ui/conn_tree.rs`** — the panel is now a stateful `Panel` instead of a free `show_tree`:

- `pub struct Panel { listing: Listing }` with `Panel::show(ui, ctx: Ctx<'_>, look) -> Vec<TreeAction>`;
  `Ctx` carries `profiles`, `revision`, `links`, `filter`, `failed`, `current_db` (the old free-function
  parameters, grouped because the method would otherwise have 9 arguments — clippy `too_many_arguments`).
- `Listing` caches the folders and their profiles between frames: `refresh` returns untouched while
  `filter`, `revision` and the profile count are what it was built from, and rebuilds (sort of indices by
  `profiles::list_order`, then group by folder, drop id-less profiles and empty folders) otherwise.
  Members are `(id, index-into-profiles)`, so nothing is copied and the rows always read the live profile.
  `Listing::builds` counts the rebuilds.
- `show_members` virtualises a folder's rows the way `explorer::show_rows` does: rows above the viewport
  and below it become `add_space`, only the rows inside `ui.clip_rect()` are laid out, at the fixed
  `branch_row_height`. A profile whose connection is open, or that carries a connect failure, is drawn
  whole — what hangs under such a row is not a row of the panel's height, and the object tree already
  virtualises itself against the same clip rect. No nested scroll area (Y-16 holds).
- `listed()` is gone; the test helper `folders(...)` now reads the painted panel instead of a private helper.

**`src/ui/profiles.rs`** — `list_order` (the folder/environment/name order, now used by both `grouped`
and the panel's listing) and `folder_label` (`NO_FOLDER` for the folderless) are `pub(crate)`.

**`src/ui/app.rs`, `src/ui/app/view.rs`, `src/ui/app/connection.rs`** — the app owns the panel
(`connections: conn_tree::Panel`) and a `profiles_revision: u64` bumped by `reload_profiles`, the one
place `self.profiles` is written; `show_panels` hands both to `Panel::show`.

**Tests**

- `conn_tree::tests::the_listing_is_built_again_only_when_the_filter_or_the_profiles_change` — ten idle
  frames build the listing once, a typed filter once more, an edited profile once more, and the frame
  after the edit lists what the profiles are now. Fails when `refresh` loses its guard.
- `conn_tree::tests::a_folder_longer_than_the_panel_draws_its_viewport_and_scrolls_to_its_last_profile` —
  1 000 profiles in one folder: a frame paints < 40 rows and lays out < 400 widgets
  (`ctx.viewport(|s| s.prev_pass.widgets)`; measured 213 laid out, and 8 013 when the virtualisation is
  removed), and scrolling down reaches `Seed 0999` — the skipped rows really do take their space.
- `app::tests::tree::the_tree_lists_the_profiles_the_store_holds_now` — a profile moved to another folder
  comes over into the tree. Fails when `reload_profiles` stops bumping the revision (the stale listing
  keeps drawing it under the folder it left).
- `a_profile_the_store_has_no_row_for_is_not_listed` now asserts through the drawn panel.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — 2 008 lib tests, plus the integration suites (16 + 7 + 6 + …), all green.

The card touches no query, so the live SQL suite is not required; the scratch servers were up, so it was
run anyway: `… cargo test --test live -- --ignored --test-threads=1` → 108 passed, and
`--test uat` → 15 passed.

## Perf — `cargo run --release --example perf_load` (`startup_1k_100k`)

| profiles | idle median / p95 / max ms | first frame ms | app build ms |
|---|---|---|---|
| 1 000 before | 3.93 / 4.22 / 4.30 | 4.01 | 23.7 |
| 1 000 after | 0.15 – 0.16 / 0.17 – 0.23 / 0.19 – 0.35 | 0.16 – 0.17 | 6.3 – 6.7 |
| 5 000 after | 0.17 / 0.18 / 0.21 | 0.18 | 10.7 |
| 20 before | 0.16 / 0.17 / 0.21 | 0.19 | 9.1 |

Acceptance p95 ≤ 1 ms met, and the idle frame no longer grows with the number of profiles. The other
scenarios are unchanged: `idle_20_links_50_tabs` 0.26 / 0.28, `tab_switch_50_tabs` 0.79 – 0.84 /
0.82 – 0.89, `idle_repaints` 0.27 ms/frame with the one `health.rs:21` site, `rss_open_close` 240 %.
No perf example scenario was added or changed — `startup_1k_100k` already reports the idle frame for
`PERF_PROFILES`.

## Left open

- Virtualisation is per folder: a store with hundreds of folders each holding a few profiles still lays
  out every folder header and its rows. The measured case (1 000 profiles, one folder) is flat.
- `profiles::folder_label` duplicates the private `tabs::folder_label`; switching `tabs.rs` to the shared
  one is outside this card's boundaries.
- The listing's freshness rests on `reload_profiles` bumping `profiles_revision` (plus the profile-count
  guard). A future writer of `app.profiles` that skips it is caught by the app test only for a folder
  move; a pure reorder would slip through.
- The release-only sort perf test in `examples/perf_core.rs` was not touched; it can fail in a debug
  build.

KANBAN-DONE Y-51
