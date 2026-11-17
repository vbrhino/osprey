# Y-53 implement r2

Round 2 of the card: the code of r1 stands (the trees read each link's own database, the bar borrows
its names, the compare window is not built while it is closed), r2 answers the review — the tests
that were missing, and the doc line that contradicted the code.

## What r2 changes

| review point | what r2 does |
|---|---|
| test-coverage 1 — the bar's copy of `server`/`database` cancels out of the differential, no failing test | new `the_bar_takes_no_block_for_the_connection_it_names`: the bar of an open connection is drawn alone and pinned at 705 blocks over 10 frames (it costs 700) |
| test-coverage 2 — a copy inside `show_profile` is equal in both apps, the tree half of the scope was guarded by accident | new `the_panel_takes_no_block_per_connection_row_it_draws`: two apps whose panels draw 20 and 22 rows, the extra rows pinned at 425 blocks a row (a row costs 420) |
| test-coverage 3 — no absolute number, 0-vs-0 and 500-vs-500 pass alike | both new tests assert absolute ceilings; the whole-frame test keeps its exact equality |
| architecture — `.kanban/architecture.md:975` still says `Ctx` is given "the database each profile is on" | the line now reads: the open `links` — each carrying the database it is on |
| code-guidelines / architecture — `profile_label` still cloned a `String` a frame | `profile_label` returns `Cow<'_, str>`: borrowed from the profile, owned only when a folder and a name are put together |
| test-coverage 7 / architecture — the perf criterion has no measurement in the diff | measured again this round, recorded below |

## Files changed (whole card)

- `src/ui/conn_tree.rs` — `Ctx` loses `current_db`; a profile row reads the database off its own
  link (`session.context.database`).
- `src/ui/app/view.rs` — no per-frame `HashMap<i64, String>` in `show_panels`; the bar borrows
  `server` (`as_deref`) and `database` (`as_str`); `CONFIRM_WRITES_ON/OFF` constants instead of a
  `format!` a frame; `profile_label` returns `Cow<'_, str>`.
- `src/ui/app/schema_compare.rs`, `src/ui/schema_compare.rs` — `show_schema_compare` returns while
  the window is closed (`SchemaCompare::shown`), so no `Connection { name, databases }` is built per
  SQL link per frame. Scope growth, as the architecture review noted: one accessor, one early return.
- `src/ui/app/tests/frame_alloc.rs`, `src/ui/app/tests/mod.rs` — the counting allocator and the three
  tests.
- `.kanban/architecture.md` — the `Ctx` doc line.

## Tests

`src/ui/app/tests/frame_alloc.rs` installs a counting `#[global_allocator]` (a thread-local `Cell`,
`dealloc` untouched) and counts blocks over 10 frames after 6 warm-up frames. Counts are stable
across runs. Three tests, one bug each:

| test | what it pins | mutation that makes it fail |
|---|---|---|
| `a_frame_copies_nothing_of_the_connections_it_holds_open` | whole frames, 20 held connections vs 22, 23 390 blocks both — equal exactly | compare window built while closed: 23 390 vs 23 410 |
| `the_panel_takes_no_block_per_connection_row_it_draws` | the panel alone, 20 rows vs 22 rows: 840 blocks for the 2 extra rows, ceiling 850 | `show_profile` takes its link's database by copy again: 860 |
| `the_bar_takes_no_block_for_the_connection_it_names` | the bar alone, 700 blocks over 10 frames, ceiling 705 | `server` back to `to_owned()`: 710 |

Each mutation was applied, compiled and run; each failed the test named, and was reverted.

An earlier attempt attributed blocks to Osprey frames through `std::backtrace` so the pins could be
narrower. Under this crate's `debug = 0` the traces are not reliable enough — a copied `String` was
sometimes read as egui's — so the tests count whole windows and pin them instead. The pins are tight
by design: a row may not take a block a frame more than it does today, and the failure names the
number.

## Verification

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

exit 0: 2 019 lib tests passed (6 ignored), plus 16 + 7 + 6 + 4 + 3 + 2 + 1 + 1 in the other
targets. The card touches no query; the scratch servers were up, so the live suites were run anyway:
`cargo test --test live -- --ignored --test-threads=1` 108 passed, `--test live_redis` 23,
`--test live_es` 51, `--test uat` 15.

## Perf

`PERF_ONLY=idle_20_links_50_tabs PERF_LINKS=50 PERF_RUNS=400 cargo run --release --example perf_load`
on the current tree: median 0.30 ms, p95 0.51 ms, max 0.59 ms.

Acceptance "50 links open, idle frame p95 ≤ 1 ms": met.

Blocks a frame at 20 open connections, from the counting test: 2 387 before the card, 2 339 now, and
flat in the number of open connections (2 339 at 22 as well).

## Left open

- `link.tree.databases()` still returns an owned `Vec<String>` a frame for the bar's database picker,
  and with the compare window open `Connection { name, databases }` is still built per connection per
  frame. Borrowing those means `Tree::databases` / `Explorer::databases` returning borrowed names —
  `src/ui/tree.rs` and `src/ui/explorer.rs`, outside this card's boundaries.
- The counting allocator is installed for the whole lib test binary; every test runs through it. The
  counter is a thread-local `Cell` and nothing else changes, so the cost is a per-thread increment.
- The bar's database combo still has no accessible name; the new harness turns kittest's
  accessibility check off for that reason, as `tests/accessibility.rs` does. Not this card's fix.
- The perf criterion stays a measured criterion: `examples/perf_load.rs` covers it, nothing in the
  diff asserts the 1 ms.

KANBAN-DONE Y-53
