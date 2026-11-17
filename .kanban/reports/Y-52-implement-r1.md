# Y-52 — implement r1

Branch `kanban/Y-52`, commits `a730d2d` (perf scenario), `d454586` (the bar), `8f5334a` (perf scenario measures the scan).

## What changed

**`src/ui/tabs.rs`**

- `TabOwner<'a>` borrows: `folder: &'a str`, `name: &'a str` (was `String` × 2 → two heap clones per tab per frame).
- `show_bar(&mut self, ui, owners: Owners<'_>)` replaces `show_bar(…, owner_of: impl Fn(Option<i64>) -> Option<TabOwner>)`.
  A closure cannot hand out a `TabOwner` that borrows the profiles it captured (E0106: the returned lifetime has no
  input to bind to), so the bar takes the data instead — the same `Ctx`-shaped hand-off `conn_tree::Panel::show` uses
  since Y-51. `Owners { profiles: &[Profile], revision: u64 }`.
- `Tabs` gains `bar: Bar`, the bar's lookups kept between frames:
  - `by_id: HashMap<i64, usize>` — where each saved connection sits, rebuilt only when the saved connections change
    (count + `profiles_revision`, the Y-51 guard); the per-tab lookup is one hash probe, not a scan of the list.
  - `bound: Vec<Option<i64>>` — the profile id of every tab the folders were built from; a tab opened, closed or
    retargeted is noticed exactly, whoever changed it (`app/connection.rs` writes `tab.profile_id` directly).
  - `folders: Vec<usize>` + `unbound` — the bar's folder row, sorted and deduped once per change instead of per frame,
    named through one of its profiles so no label is copied.
  - `Bar::profile` answers a tab's `profile_id` from `by_id`.
- `group_of` now borrows the folder out of the owner without re-referencing (`folder: owner.folder`).

**`src/ui/app/panels.rs`** — `show_editor` hands the bar `Owners { profiles: profiles.as_slice(), revision: *profiles_revision }`
instead of building a `TabOwner` per tab; the `Profile` and `profile_color` imports are gone (the bar colours its own dots).

**`examples/perf_load.rs`**

- New scenario `idle_1k_profiles_50_tabs` (`in_default_run: true`): `PERF_PROFILES` saved connections (default 1 000),
  `PERF_LINKS` of them open, `PERF_TABS` tabs bound to the open ones; reports `budget_ms = 1.0` and `over`.
- `load_store(links, tabs, profiles)` — the open connections are named `Link NN` and the closed ones `Idle NN`, so the
  open ones are the **last** the store's list returns. Without that the old `iter().find` hit within the first rows and
  the scenario measured nothing (first run of the scenario showed before == after, 0.52/0.54 at 50 000 profiles).
- `frame_line` takes the p95 budget its scenario's acceptance names (the 16 ms app budget stays for the old rows).

## Tests

- `ui::tabs::tests::the_bar_lists_the_folders_of_the_connections_it_is_shown` — the rows follow the saved connections:
  a connection moved to folder `C` at a new revision lists `C` and not `A`, with the open tabs unchanged. Fails when
  `Bar::refresh` stops noticing the saved connections (`profiles_are_new = false` → red, checked).
- `ui::tabs::tests::a_tab_bound_to_a_connection_the_app_no_longer_has_is_a_tab_of_no_connection` — a tab still bound to
  a deleted connection gets the `No connection` row and its tab is reachable there. Fails when `unbound` is computed as
  "a tab with no profile id" (`bound.iter().any(Option::is_none)` → red, checked).
- The tab-change side was already pinned by Y-22: `tabs_are_new = false` turns
  `closing_the_last_tab_of_a_folder_drops_its_label` red (checked). No new test for it.
- The Y-22 tab bar tests keep their assertions; only their fixture moved: `owner_of` (a closure) became `profiles()`
  (real `Profile`s, each carrying the same pill colour so the dot tests still pin the profile's colour), and `run` /
  `strip` delegate to `run_on` / `strip_on` which take the saved connections and the revision.
- perf example: the default-run list test gained the new scenario; the `frame_line` tests pass its budget.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — 2 012 lib tests (was 2 010) plus the integration suites, all green.

The card touches no query; the scratch servers were up, so it was run anyway:
`… cargo test --test live -- --ignored --test-threads=1` → 108 passed; `--test uat` → 15 passed.

## Perf — `cargo run --release --example perf_load` (`idle_1k_profiles_50_tabs`)

50 tabs, 20 links open, the open connections sorting last. median / p95 / max ms:

| saved connections | before | after |
|---|---|---|
| 1 000 (300 frames) | 0.31 / 0.45 – 0.46 / 0.55 – 0.63 | 0.29 – 0.31 / 0.31 – 0.43 / 0.34 – 0.49 |
| 10 000 (200 frames) | 0.61 / 0.64 – 0.66 / 0.70 – 0.71 | 0.35 / 0.38 / 0.41 – 0.45 |
| 50 000 (150 frames) | 2.00 – 2.04 / 2.14 – 2.21 / 2.20 – 2.54 | 0.64 – 0.65 / 0.67 – 0.68 / 0.73 |

Acceptance "50 tabs and 1 000 profiles, frame p95 ≤ 1 ms": met (0.31 – 0.43 ms). Honest reading: at that exact load the
frame was already under the budget before the change — the O(tabs × profiles) term only bites as the saved list grows,
where the fix is 3× (50 000: p95 2.2 → 0.68, `over: true` → `false`). The two `String` clones per tab per frame are gone
either way.

Other scenarios unchanged: `idle_20_links_50_tabs` 0.26 / 0.32, `tab_switch_50_tabs` 0.78 / 0.82,
`startup_1k_100k` idle 0.15 / 0.16 (first frame 0.16, app build 6.0 ms), `idle_repaints` 0.26 ms/frame with the one
`health.rs:21` site, `threads_real_links` 1.05 threads per link.

## Left open

- `.kanban/architecture.md` §"Tab bar" still shows `TabOwner { folder: String, … }` and
  `show_bar(…, owner_of: impl Fn(Option<i64>) -> Option<TabOwner>)`. The card's scope changes both; the architecture file
  is outside this card's boundaries, so the overseer folds the new signature in.
- The rows stay fresh through `reload_profiles` bumping `profiles_revision`, plus the profile-count guard. A future writer
  of `app.profiles` that skips the bump is caught only when the count changes — the same seam Y-51 leans on.
- Row 2 (the environment pills of the shown folder) still walks the tabs every frame: O(6 × tabs), no allocation. Not in
  the card's scope; the folder row was.
- `tabs::folder_label` still duplicates `profiles::folder_label` (Y-51 noted it; switching is outside these boundaries).
- The release-only sort test in `examples/perf_core.rs` was not touched; it can fail in a debug build.

KANBAN-DONE Y-52
