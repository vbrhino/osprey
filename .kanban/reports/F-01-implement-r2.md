# F-01 implement — round 2

## Review findings fixed
- architecture / test-coverage: `BUNDLED` is now `(Kind, name, text)`, and `load` filters on engine. `load(Kind::Redis | Kind::Elastic, None)` is empty. New test `the_bundled_sql_scripts_are_listed_for_sql_server_only`.
- architecture: duplicate titles. `load` leaves out a user script whose title is already listed, so each palette row opens what it names. Test `a_user_script_titled_like_a_listed_one_is_left_out`.
- test-coverage: hermetic app tests. New `App.diagnostics_dir` field: `None` in `with_worker` (tests), `diag::user_dir()` in `start` (real app). `src/ui/app/diag.rs` reads that field.
- test-coverage: reload on Ctrl+P. New app test `a_script_dropped_while_the_app_runs_is_listed_at_the_next_ctrl_p`.
- test-coverage: the activity live test asserts the full column list.
- test-coverage: permission codes 297, 300 and 229 are each tested.
- test-coverage: the title fallback is tested (`a_script_without_a_title_is_listed_under_its_file_name`).
- code-guidelines:
  - The palette keeps prebuilt `Diagnostics: <title>` labels and borrows them per frame (`mem::take`), with no clone or `format!` per title per frame.
  - `parse` builds its result after reading the header.
  - `PERMISSION_CODES` are fixed patterns.
  - Scratch dirs in tests are removed by a drop guard.
- Activity live test race (found during round 1 wrap-up): it now polls until the waiter's row has `command = WAITFOR`.

## Files (round 2)
`src/diag/mod.rs`, `src/ui/palette.rs`, `src/ui/app.rs` (field, init, set in `start`), `src/ui/app/diag.rs`, `src/ui/app/tests/diag.rs`, `tests/live.rs`.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green. Lib: 1083 passed, 5 ignored. Other suites ok.
- Live on 14330, full suite: `cargo test --test live -- --ignored --test-threads=1` gave 58 passed. The two diagnostic live tests were also run 3 more times in a row, all green.

## Open
- `user_dir()` duplicates `ProjectDirs::from("", "", "mssql-ui")` from `store/db.rs`, whose helper is private and outside this card's boundaries. A shared helper is for the store owner.
- `src/ui/app.rs` is outside the listed boundaries. It now has about 10 changed lines: the `mod` line, the palette arm, the Ctrl+P hook, the event hook, and the `diagnostics_dir` field and its init.
- Public items beyond the architecture: `diag::{Diagnostic, parse, load, user_dir, explain_failure}`, `Palette::set_diagnostics`, `PaletteAction::Diagnostic`.
- `needs` is detected from tiberius's `(code: N,` text, because `QueryFailed` carries only a string.
- The input buffer of a sleeping head is the session's last batch. For this app's own worker that batch is the context probe, so the live test asserts that the text is present.

KANBAN-DONE F-01
