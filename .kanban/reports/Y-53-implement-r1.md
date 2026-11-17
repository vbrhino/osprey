# Y-53 — implement r1

Branch `kanban/Y-53`, commits `fdff79a` (the trees and the bar borrow), `d5ae685` (the counting test
and the compare window), `b337916` (the count compares whole frames).

## What changed

**`src/ui/conn_tree.rs`** — `Ctx` loses `current_db: &'a dyn Fn(i64) -> Option<String>`. The panel
already holds every open link mutably, so `show_profile` destructures `session` with `tree`,
`favorites`, … and borrows the database the connection runs in off that same link:
`session.context.as_ref().map(|c| c.database.as_str())` — no lookup, no clone, and the tree reads the
link it is drawing rather than what the app remembered about it. `show_profile` loses its
`current_db` parameter; the fixed signature `Panel::show(&mut self, ui, ctx: Ctx<'_>, look)` is
unchanged, and `TreeCtx::current_db: Option<&'a str>` is what it was.

**`src/ui/app/view.rs`**

- `show_panels` no longer builds `current: HashMap<i64, String>` (a `String` clone per link per
  frame) nor the `current_db` closure that cloned out of it.
- `show_connection` borrows: `server: &str` and `database: Option<&str>` instead of `to_owned()` /
  `clone()`. The frame's closure only ever read them, so the borrow of the link ends where it did
  before; `if let Some(current) = database` replaces the now needless `as_deref`.
- `confirm_writes_label(on) -> String` (a `format!` per frame) becomes the two consts
  `CONFIRM_WRITES_ON` / `CONFIRM_WRITES_OFF`; the drawn words are the same, and the tests that name
  them are unchanged.

**`src/ui/app/schema_compare.rs` + `src/ui/schema_compare.rs`** — outside the brief's file list,
found by the counting test: `show_schema_compare` built `Vec<Connection>` — a `name: String` clone
per SQL link, plus its database list — in **every frame, while the compare window was closed**.
`SchemaCompare::shown()` is the window's `open` flag; the app returns before building the list when
the window is not on screen. `show` already returned `None` in that case, so nothing else moves.

**`src/ui/app/tests/frame_alloc.rs`** (new) — `Counted`, a `#[global_allocator]` for the test binary
that wraps `System` and counts the blocks handed out per thread, and
`a_frame_copies_nothing_of_the_connections_it_holds_open`: two apps, 20 open connections each, the
wider one holding 2 more that its filter keeps out of the panel — so the panel draws the same rows
in both and only what the app does *per connection it holds open* may differ. 6 warm-up frames,
then 10 frames counted whole. The ends of the connection threads are held by the test: a dropped
channel reads as a thread that ended.

## Tests

- `ui::app::tests::frame_alloc::a_frame_copies_nothing_of_the_connections_it_holds_open` — the wider
  app may not take one block more from the heap. Red before, checked twice: with the compare-window
  gate removed it fails by 20 blocks over 10 frames, and with a `Vec<String>` of the links' databases
  built per frame (the shape of the old `current` map) it fails the same way. Green after, stable
  over five runs.
- The tree hand-off itself is now structural: there is no lookup left to hand a copy through. What
  the tree *shows* of the current database stays pinned by the existing explorer and app tree tests;
  the Y-51 panel tests and the bar tests (`the_bar_names_the_database_its_queries_run_in`,
  `the_bar_shows_the_server_line_in_weak_text`, the gate tests naming `Confirm writes: off/on`) all
  keep their assertions.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
exit 0 — 2 017 lib tests passed (6 ignored; one more than before this card) plus the integration
suites, all green.

The card touches no query; the scratch servers were up, so the live suites were run anyway:
`… cargo test --test live -- --ignored --test-threads=1` → 108 passed; `--test live_redis` → 23;
`--test live_es` → 51; `--test uat` → 15 passed.

## Perf

Blocks per frame at 20 open connections, from the counting test (10 frames, whole counts):

| | 20 connections | 22 connections |
|---|---|---|
| before (both sites) | 2 387 | 2 391 |
| after | 2 339 | 2 339 |

48 blocks a frame less, and the frame no longer grows with the connections that are open.

`cargo run --release --example perf_load` (`idle_20_links_50_tabs`, `PERF_RUNS=400`, three runs each):

| links | before median / p95 / max ms | after median / p95 / max ms |
|---|---|---|
| 1 | 0.18 / 0.32 / 0.38–0.40 | 0.18 / 0.29–0.32 / 0.33–0.44 |
| 50 | 0.28–0.30 / 0.46–0.52 / 0.58–0.70 | 0.28–0.30 / 0.46–0.51 / 0.54–0.67 |

Acceptance "50 links open, idle frame p95 ≤ 1 ms": met, 0.46–0.51 ms. The wall clock did not move
measurably — in this scenario the panel draws a row and a tree per open connection, and that egui
work is what the remaining ≈ 2 µs per link per frame is made of. The other scenarios are unchanged:
`idle_20_links_50_tabs` 0.27 / 0.29, `tab_switch_50_tabs` 0.83 / 0.86,
`idle_1k_profiles_50_tabs` 0.31 / 0.32, `startup_1k_100k` idle 0.15 / 0.16,
`idle_repaints` 0.25 ms/frame with the one `health.rs:21` site.

The release-only sort test in `examples/perf_core.rs` was not touched.

## Left open

- Still cloned per frame for the **active** connection (one each, not per link): `profile_label`
  (`"folder / name"`, one `String`) and `link.tree.databases()` (a `Vec<String>` for the picker).
  Borrowing the second means `Tree::databases` / `Explorer::databases` returning borrowed names —
  `src/ui/tree.rs` and `src/ui/explorer.rs`, outside this card's boundaries.
- With the compare window **open**, `Connection { name, databases }` is still built per connection
  per frame. Same reason: `databases` is owned by the tree.
- The counting test compares two apps whose panels draw the same rows, so it pins the work done per
  *held* connection (the finding's pattern). Work done per *drawn* row is egui's and is not
  separable from it; that is the ≈ 2 µs per link above, and it belongs to the panel's rows, not to
  the app's state.
- The bar's database combo still has no accessible name (kittest's accessibility check is off in the
  new test's harness for that reason, as in `tests/accessibility.rs`). Not this card's fix.

KANBAN-DONE Y-53
