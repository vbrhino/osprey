# U-03 implement r2 (test-coverage rework)

## Changed
- `src/ui/app/tests/layout.rs`: fold test now drags the panel first and asserts the dragged width returns and the
  other panel does not move; new App-level restart test (store seeded folded -> strip shown); new test that a
  refused store write still folds and sets `settings_error`; tests use the panel/label consts; `harness_of` helper.
- `src/ui/app/tests/mod.rs`: imports the consts.
- `src/ui/app.rs`: `use view::{..}` moved to the import block.

## Not done (non-blocking review notes)
- `Panel` enum instead of `&str` in `set_folded`, dedicated table (needs migration, outside boundaries),
  `settings_error` channel, architecture.md listing of the new store methods (overseer's file).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` -> green (1294 passed).

KANBAN-DONE U-03
