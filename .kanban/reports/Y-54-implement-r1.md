# Y-54 — implement r1

## Changed

| File | What |
|---|---|
| `src/ui/doc_view.rs` | `Held.set` is now `Option<Weak<ResultSet>>` instead of `Option<Arc<ResultSet>>`; `Held::of` downgrades, `Held::holds` upgrades the handle before comparing addresses. Three tests + two test helpers (`hits(rows)`, `frame_of`). |

No other file changed: the signature of `doc_view::cached` is untouched, so `src/ui/app/view.rs` is
unaffected.

`value_view` (the card's second bullet): its cache entry (`Entry`) holds `cell: (grid,row,col)`,
the byte length and `Arc<[u8]>` — a copy of one cell, capped at `MAX_VALUE_BYTES` (1 MiB) in
`Value::of`. It never holds an `Arc<ResultSet>`, so there is nothing to release there; the same
holds for `cell_view::Prettified` (one cell's text). Checked, no change.

## Design note

The card offered "pointer + generation or the query id". A raw `Arc::as_ptr` alone is unsound: the
freed set's address is handed to the next search's set and the pane answers with the old document.
A generation would have to live on `ResultSet` (`src/model/result.rs`) or come from the tab's query
id (`src/ui/app/view.rs`) — both outside this card's boundaries. `Weak` is the sound form of
"pointer + generation" inside `doc_view`: `upgrade()` fails for a set that is gone, so an address
match is only ever made against a set that is still alive. Cost left behind in egui's `IdTypeMap` is
one dead `ArcInner` header (~88 B) per pane scope, not the arena.

## Tests

- `a_closed_tab_frees_its_rows` — 100 000-row hits set shown, then the tab's `Arc` dropped: the
  test's `Weak` no longer upgrades. Fails on the old code ("the pane still holds the set").
- `a_hit_shown_over_ten_frames_is_read_once` — same `Arc<Document>` back over 10 frames
  (`Arc::ptr_eq`), i.e. the row is read once, not per frame.
- `another_set_answers_with_another_document` — the old set is dropped before the next search's set
  is built; the pane must read the set on screen, not answer with the freed one's document. Fails
  when the identity check is dropped (id `7` instead of `8`).

Verified by mutation: reverting `Held` to `Arc<ResultSet>` fails tests 1 and 3; the other five
doc_view tests still pass, so the new ones are the ones carrying the finding.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- fmt: clean.
- clippy `--all-targets -D warnings`: clean, no warnings.
- `cargo test -q`: 2022 passed / 0 failed (lib) + 3, 1, 4, 2, 7, 16, 6 passed in the other targets,
  0 failed. The release-only sort perf test did not fail in this debug run.
- Live SQL suite: not run — the card touches no query (card boundary: `doc_view.rs`,
  `value_view.rs`, tests).

Measurement, release:

```
PERF_OUT=/tmp/perf-y54.json cargo run --release --example perf_load
```

All default scenarios inside budget: `rss_open_close` 8 096 KiB start → 19 872 open → 20 272 all
closed (250 % of start, the allocator's macOS behaviour of finding 7, unchanged);
`idle_20_links_50_tabs` p95 0.28 ms (budget 16); `tab_switch_50_tabs` p95 0.80 ms (16);
`idle_1k_profiles_50_tabs` p95 0.31 ms (1); `startup_1k_100k` first frame 0.15 ms;
`idle_repaints` settled, 0.25 ms/frame. Output kept in `/tmp/perf-y54.json`, outside the repo.

## Open

- `examples/perf_load.rs` has no scenario for the document pane (finding 5 was read from the code,
  not measured end to end — `~/Agent/ce/mssql-ui/perf-round.md` §"Not measured"). Adding one means
  an ES tab with a large set and a picked cell in `examples/`, outside this card's boundaries; the
  release itself is proven by the `Weak` test instead.
- Committed on the current branch as `e116e14 Y-54: the document pane holds a weak handle, not the
  set`; not pushed.

KANBAN-DONE Y-54
