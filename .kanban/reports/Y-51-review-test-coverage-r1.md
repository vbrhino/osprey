# Y-51 review — test-coverage (r1)

Lib tests: 2008 pass.

Findings:

- src/ui/conn_tree.rs `show_members` — the "whole row" branch (`open` / `failed` rows drawn outside the fixed-height run, runs split around them) has no test. Both viewport tests use 1 000 plain profiles with no link and no failure. A bug there (wrong run end, dropped space, an open connection in the middle of a long folder skipped or drawn twice, a failed message lost for a skipped row) passes every test. Needs: long folder with one open link and one `failed` entry mid-list, scrolled to it; assert the row, its tree/message is painted and the last profile is still reachable.
- src/ui/conn_tree.rs ~l.1647-1670 (`a_folder_longer_than_the_panel…`) — only top and bottom of the list are checked. Nothing scrolls to the middle: the `above`/skipped-space arithmetic (`space + row <= above`) is only exercised at scroll 0 and at the end. An off-by-one-row drift (spacer too small/large) would still show "Seed 0999" at the end. Assert a mid-scroll frame paints the expected row range (name at the viewport, neighbours present, no gap).
- src/ui/conn_tree.rs same test — the assertion `drawn.texts().contains("Seed 0000") && !…"Seed 0999"` is duplicated verbatim (two blocks, one before and one after `laid_out`). Second one catches nothing the first doesn't; drop it.
- src/ui/conn_tree.rs same test — "lays out" bound `laid_out < 400` / `rows < 40` is loose and unrelated to viewport height (400×600?); a regression to laying out ~35 rows × 10 widgets would pass. Tighten relative to the panel height / row height, or compare against a short list.
- Acceptance "perf: idle frame with 1 000 profiles p95 ≤ 1 ms" — no test or bench enforces it (only the structural proxy above). Acceptable if verified manually, but nothing guards a regression; at minimum record the measurement.
- src/ui/conn_tree.rs `Listing::refresh` — key includes `count`, but no test changes the profile count with the same revision and filter, nor changes revision without changing anything else. The counter test bumps revision on an edited profile only, so `count` guard is untested (harmless but untested; either test or drop it).
- Multiple folders in the viewport path (folder headers between long runs; `view`/cursor per folder) — the virtualisation tests use one folder only.

Not findings: counter test (10 idle frames → 1 build, filter → +1, edit → +1) is sound; app-level `the_tree_lists_the_profiles_the_store_holds_now` would fail without the revision bump in `reload_profiles` (only writer of `app.profiles`); filter/folder/no-id tests were rewritten onto painted output and still assert order.

VERDICT: rework

KANBAN-DONE Y-51
