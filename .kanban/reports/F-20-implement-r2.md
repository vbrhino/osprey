# F-20 implement r2

## Changed
- Architecture 1/2/3/4:
  - `src/ui/app.rs`: opening Ctrl+P / Ctrl+Shift+F and choosing a hit (`OpenHit`) cancel the running search; new `search_profile` so a hit opens on the connection that was searched, not the tab now on screen.
  - `src/ui/app/everywhere.rs`: "All databases" before the tree listed databases says so in the palette (`NOT_LISTED`).
  - `src/ui/palette.rs`: stored hits capped at `HIT_LIMIT` with a "Showing the first 200 hits" note; hit list in a `ScrollArea` (200 rows overflowed the window).
- Code guidelines: `hit_label` reuses `complete::kind_name` (now `pub(crate)`); `if/else` instead of match on bool.
- Tests: `tests/catalog.rs` (streaming hits, failure continues, stale id dropped, run ends, scope, OpenHit, `find_ignoring_case` now `pub(super)` in `panels.rs`), `editor.rs` (`reveal`), `palette.rs` (Esc cancels, empty Enter, scope flag, click, labels, cap), `tests/live.rs` (column hit, view and function kinds).
- Not done: `MatchIn::Column(String)` refactor (taste), clone trimming, non-live row-mapping test of `catalog::search`, profile-mismatch test, live multi-database check.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1201 unit tests). Live `search_finds_a_string_inside_a_procedure_body` passes on 127.0.0.1:14330.

KANBAN-DONE F-20
