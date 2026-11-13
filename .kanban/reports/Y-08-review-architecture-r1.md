# Y-08 review — architecture (r1)

Scope judged: `git diff build...HEAD` (6489849, d2b562d, ddca29b). Files touched match the card's boundaries
(`es/index_query.rs`, `es/reply.rs`, `ui/grid.rs`, `tests/live_es.rs`); no `Cargo.toml`/`mod.rs`/`lib.rs`
change; no new `pub` item (all new items `pub(crate)`); parsing of highlights runs in `shape` on the ES
worker thread, no new channels or blocking in the UI. `cargo fmt --check` and clippy clean; `cargo test -q`
1541 passed, 1 failed (`ai::runner::tests::output_resets_the_idle_timeout`, timing test outside this card).

## Findings

- `src/es/reply.rs:183` (+ `src/ui/grid.rs:651`, `:884`) — the `\u{1}`/`\u{2}` markers are stored as data
  in the `ResultSet` and stripped ad hoc only in the grid's Ctrl+C / TSV paths. Every other consumer of the
  set gets them raw at HEAD: Copy as (IN-list, INSERT, Markdown, JSON via `App::copy_set_as` →
  `model::copy_as`, `src/ui/app/export.rs:201`), file export (`model::export`), and the cell viewer
  (`src/ui/app/export.rs:260`). — Invisible control characters land in the clipboard, in exported files
  and in the viewer, which the card forbids ("markers never shown"). The fix also needs one owner: put a
  single strip helper next to `MATCH_START`/`MATCH_END` and apply it wherever a `MATCH_TYPE` cell leaves the
  grid (copy_as, export, viewer, grid copy), instead of one private copy per call site (an uncommitted
  edit in the worktree already adds a third copy in `export.rs` for the viewer only).
- `src/ui/grid.rs:421` and `:600` — `matched_columns` and `show_match` each call `match_lines` for every
  visible row every frame (fresh `String`/`Vec` per line, `format!` of each line, linear column-name search
  per field). — Breaks the rule "the UI never formats a cell"; cheap at ~30 visible rows but it is parsing
  work that `shape` on the worker could do once. Low priority; acceptable if kept, but do not grow it.
- `src/ui/grid.rs:7` — the engine-neutral grid (shared by SQL, Redis, ES) now imports `es::reply` and
  switches behaviour on the magic type name `"es_highlight"`. — Couples the generic grid to one engine.
  Minor; if the constants and `match_lines` moved to `model::result` (a column kind for marked text) the
  grid would stay engine-agnostic. Not a rework reason on its own.

VERDICT: rework
KANBAN-DONE Y-08
