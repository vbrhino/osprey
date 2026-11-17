# Y-51 — implement r2

Branch `kanban/Y-51`, commit `f24921a` on top of r1 (`fe104c8`, `9da2f2c`). Round 2 answers the three
r1 reviews: test-coverage said *rework*, architecture and code-guidelines said *accept* with findings.

## What changed

**`src/ui/conn_tree.rs`**

- `Listing`'s `Folder` now carries its `header` (`"📁 clients"`) built when the listing is built, and the
  `CollapsingHeader` is salted with it. No `String` is made per folder per idle frame
  (code-guidelines r1).
- Test helpers: `Pane` (panel + profiles + links + filter + failures) and `frame_pane` / `scroll` are the
  general forms; `frame_switched` and `scroll_down` are thin wrappers. A test can now drive a panel that
  has a connect failure and keep one panel across its frames.
- `a_folder_longer_than_the_panel_draws_its_viewport_and_scrolls_to_its_last_profile` rewritten: the
  duplicated assertion is gone; the bound is tied to the panel (`pitch` measured from the painted rows,
  `fits = 800 / pitch`), and a mid-scroll frame is pinned — neighbours one pitch apart, a screenful, the
  first row at the panel top, and that row equal to `scrolled / pitch` (egui's own scroll offset, read
  through `iter_temp_by_type::<egui::scroll_area::State>`).
- New `a_folder_draws_its_open_and_failed_rows_whole_and_keeps_the_rows_around_them_in_order` — 300
  profiles, an open link at 180 and a failure at 190, scrolled two notches: both rows painted once, the
  failure message and the tree ("loading…") painted under them, the tree asking `Node::Databases`, and
  row 299 still at the end of the space.
- New `two_long_folders_scroll_their_rows_one_viewport_at_a_time` — 150 + 150 profiles in two folders:
  the panel opens on a viewport of the first, scrolled into the second its rows are neighbours and no
  more of them than the panel holds.
- `the_listing_is_built_again_only_when_the_filter_or_the_profiles_change` now also changes the profile
  **count** with the same revision and filter: the `count` guard is exercised, so it stays (architecture
  r1 called it a second key; it is the one that keeps a listing from holding a row the store no longer
  has, and a test now needs it).

**`examples/perf_load.rs`** — `startup_1k_100k` reports `idle_budget_ms: 1.0` and `idle_over` next to the
idle p95, so the card's acceptance number is in the output and a regression is visible
(test-coverage r1: "at minimum record the measurement"). Reporting only; the example still never gates.

**`.kanban/architecture.md`** — the `ui/conn_tree.rs` entry names `Panel` / `Panel::show` / `Ctx` and the
current `TreeAction` variants instead of the removed `show_tree` (architecture r1). Written as current
truth, no history.

## Tests catch the bugs they claim

Each mutation applied on top of r2, then reverted; `cargo test --lib conn_tree`:

| mutation | caught by |
|---|---|
| no virtualisation (draw every row) | viewport test, whole-row test, two-folder test |
| no space below the viewport | viewport test (last row never reached), whole-row, two-folder |
| skip no rows above (`while false`) | viewport test — 9 000 widgets laid out |
| skip too many rows (`above + 1 000`) | viewport test (row ≠ offset), plus five older tests |
| `above` off by 900 px | viewport test, whole-row, two-folder |
| open/failed rows treated as fixed height | whole-row test, plus the five sticky-path/long-list tests |

An off-by-one-row in the skip condition (`space + 2 * row <= above`) changes nothing visible: the total
space is still `end * row` and egui culls what is above the clip rect, so it is not a bug worth a test.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — 2 010 lib tests (was 2 008; +2 new), integration suites green (16 + 7 + 6 + 4 + 3 + 2 + 2 + 1).

`cargo test --test uat -- --ignored --test-threads=1` → 15 passed (kittest: profile scrolled into view,
filter, folders, Y-16 frames behave as before). The live suite was green in r1 (108) and nothing in this
round touches SQL; it was not re-run.

## Perf — `cargo run --release --example perf_load` (`startup_1k_100k`)

```
profiles=1000 idle_median_ms=0.16 idle_p95_ms=0.17 idle_max_ms=0.19 idle_budget_ms=1.0 idle_over=false
first_frame_ms=0.17 app_build_ms=6.29
```

Acceptance p95 ≤ 1 ms met (0.17 ms against 4.22 ms before the card). The per-frame `HashSet`/`HashMap`
lookups over the listing that architecture r1 noted are still there — 1 000 of them cost nothing
measurable next to the 0.17 ms frame.

## Left open

- Virtualisation is per folder: hundreds of folders of a few profiles each still lay out every header and
  its rows. The measured case (1 000 profiles, one folder) is flat, and the two-folder test pins the
  behaviour that exists.
- `Listing` still walks all members per frame to find the runs around open/failed rows (O(n) cheap
  lookups). Storing run boundaries at build time would remove it; not worth it at 0.17 ms.
- The listing's freshness rests on `reload_profiles` bumping `profiles_revision`, with the profile-count
  guard behind it; a future writer of `app.profiles` that does neither is not caught.
- `profiles::folder_label` duplicates the private `tabs::folder_label`; sharing them is outside this
  card's boundaries.
- The release-only sort test in `examples/perf_core.rs` was not touched; it can fail in a debug build.

KANBAN-DONE Y-51
