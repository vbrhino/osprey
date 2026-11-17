# Y-48 plan round 1 — performance and clean-up review (evidence)

Worktree `/Users/rhino/Work/.worktrees/mssql-ui/Y-48`, branch as given. No `src/` change.

## Changed

| file | what |
|---|---|
| `examples/perf_load.rs` (new, 915 lines, committed `51c81a0`) | seven scenarios: `idle_20_links_50_tabs`, `tab_switch_50_tabs`, `rss_open_close`, `threads_real_links`, `grid_forms_1m`, `startup_1k_100k`, `idle_repaints`. RSS via `ps -o rss= -p <pid>`, threads via `ps -M -p <pid>`, repaint causes via egui's `Context::repaint_causes`. Knobs: `PERF_ONLY`, `PERF_RUNS`, `PERF_OUT`, `PERF_TABS`, `PERF_LINKS`, `PERF_PROFILES`. Real-link scenario talks only to 127.0.0.1:14330 / :16379 / :19200 / :18080. |
| `~/Agent/ce/mssql-ui/perf-round.md` (outside the repo) | the report: Numbers (a table per scenario, with the command), Findings 1–10 ranked with file:line and a proposed card each, Proposed budgets for `## Performance rules`, Not measured, Reproducing. |

Nothing else touched; `.kanban/architecture.md` not edited (budgets are proposed in the report).

## Headline numbers

- idle frame, 20 links + 50 tabs: median 0.26–0.28 ms, p95 0.29–0.41 ms (budget 16). Tab switch: 0.79 / 0.86 ms.
- idle repaints: the app draws 1 frame after the last change and asks for 0 immediate repaints in a 10 s window; the only idle site is `src/ui/app/health.rs:21` (`request_repaint_after(60 s)`). All 28 `request_repaint*` sites listed with when they fire.
- threads: 1.05 per link (20 links → 22 threads, 2 left after close — both process-global helpers). No thread outlives its link.
- memory: 8.1 MiB start → 19.4 MiB with 20 links + 50 tabs → 19.9 MiB after closing everything = **244 % of start**, so the card's "within 10 %" criterion fails; the App is dropped at that point, so the owner is the allocator's free lists, not a leak (finding 7). Per item: ≈ 15 KiB/tab, ≈ 52 KiB/fake link, ≈ 1.2 MiB/real connected link.
- grid, `NumberFormat::Comma`, 1 000 000 rows × 8: RSS +456 MiB (0.47 KiB per row drawn), frame median 1.18 / p95 1.26 / **max 55.8–68.7 ms** — the Y-40 note confirmed and quantified.
- startup on 1 000 profiles + 100 000 history rows: store open 0.3 ms, app build 23 ms, first frame 3.8 ms (≈ 27 ms total); but 1 000 profiles cost 3.6 ms in **every later frame** (0.27 ms at 20).
- baseline suites unchanged: `perf_frames` (10 scenarios) and `perf_core` (8) all `ok`, none over budget.

Top findings: (1) unbounded `Forms` cache `src/ui/grid.rs:370`; (2) connection tree regrouped and laid out per frame `src/ui/conn_tree.rs:135` + `src/ui/profiles.rs:865`; (3) tab bar clones a `TabOwner` per tab per frame `src/ui/app/panels.rs:666-677`; (4) per-link `HashMap`/`String` clones per frame `src/ui/app/view.rs:880-888,937`; (5) the document pane keeps `Arc<ResultSet>` in egui data after the tab closes `src/ui/doc_view.rs:263`; (6) `recent_objects` / `index_views` unbounded `src/store/recents.rs:56`, `src/store/views.rs:39`; (8) row-count thread/connection outlives its link `src/db/count.rs:14-26`; (9) `now_ms()` four times. Dead code: none (1 172 pub items scanned). Dependencies: only transitive version pairs, nothing first-party can go.

## Verification

Brief step 1, re-run after the change:

```
PERF_RUNS=150 cargo run --release --example perf_frames
cargo run --release --example perf_core
```

Result: all 18 scenarios `ok`, none over budget (perf_frames worst p95 7.9 ms grid_big_cells, 3.4 ms editor_type_50k; perf_core ingest_1m 172–196 ms of a 1 000 ms budget).

Board verify (`.kanban/tools.json`):

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Result: fmt clean, clippy clean with `-D warnings`, tests `2004 passed; 0 failed; 6 ignored` plus the example/integration targets all ok.

## Left open

- The report proposes cards; none is written to the board (evidence card, no fixes made).
- `examples/perf_load.rs` is in this worktree only — merging it needs a decision on which scenarios belong in the default run (`grid_forms_1m` ~36 s, `threads_real_links` needs the scratch servers).
- Not measured, and said so in the report: real-window idle CPU (harness draws no GPU frames), the `doc_view` result-set retention end to end, `recent_objects`/`index_views` growth, the cause of the 55–69 ms grid spikes (observed, attributed to the form HashMap rehash, not proven), Windows/Linux numbers.
- The card's memory acceptance criterion needs the owner's decision: reword to "holds nothing after close + open state under budget" (finding 7) or accept a 244 % RSS figure that no Rust process can improve without an allocator change.

KANBAN-DONE Y-48
