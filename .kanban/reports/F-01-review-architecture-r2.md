# F-01 review — architecture (r2)

Delta checked: `git diff 12258ff..HEAD` (7ef2d26, 47a1cb0) against r1; full card still `build...HEAD`. Boundaries kept (`src/diag/*`, `src/ui/app/**`, `src/ui/app.rs`, `src/ui/palette.rs`, `tests/live.rs`); no `Cargo.toml`, no new threads or channels; runs still go through `App::run` and the DB thread. `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` (1083 passed): green.

r1 findings:
- Bundled scripts listed for every engine — fixed: `BUNDLED` carries `Kind`, `load` filters on it; `the_bundled_sql_scripts_are_listed_for_sql_server_only` pins it.
- Duplicate titles opening the first match — fixed: `load` drops a user script whose title is already listed (bundled wins); tested.
- `<data dir>` root duplicated with `store/db.rs` — still open, minor, outside this card's boundaries; the new `App::diagnostics_dir` (set once from `diag::user_dir()` in `App::new`, None in test constructors) at least keeps a single read point in the UI and makes it injectable. Not blocking.

## Findings

- `src/ui/palette.rs:118-162` — the palette now stores `Diagnostics: <title>` labels, `mem::take`s them for the frame and strips the prefix back off by byte offset (`label[DIAGNOSTICS.len()..]`) to rebuild the title. Correct (no early return between take and restore; the prefix is ASCII and always present), but storing the titles and building the label in `row_label`/`matching_diagnostics` would avoid both the take/restore dance and the slice. Taste, not a defect.

VERDICT: accept
KANBAN-DONE F-01
