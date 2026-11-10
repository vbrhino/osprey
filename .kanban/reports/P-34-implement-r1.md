# P-34 — implement r1

Split `src/ui/app.rs` (3,298 lines) into 911 lines of app code plus a directory module of tests.

## Changed files

| file | lines | content |
|---|---|---|
| `src/ui/app.rs` | 3,298 → 911 | whole `#[cfg(test)] mod tests { … }` block replaced by `#[cfg(test)]\nmod tests;` |
| `src/ui/app/tests/mod.rs` | 466 | the module's `use` lines, `CHAR_WIDTH`, `NOT_SAVED`, `KEYCHAIN`, `BROKEN` and every helper fn (everything before the first `#[test]`), then `mod connection; mod gate; mod panels; mod run;` |
| `src/ui/app/tests/run.rs` | 233 | 7 tests: `a_query_starts_only_when_connected_and_idle` … `on_exit_ends_the_db_thread` |
| `src/ui/app/tests/connection.rs` | 514 | 20 tests: `a_store_that_cannot_be_opened_falls_back_to_memory_and_says_so` … `deleting_a_profile_removes_its_row_and_its_password` |
| `src/ui/app/tests/panels.rs` | 679 | 20 tests: `an_explored_answer_fills_the_tree_and_is_not_asked_again` … `a_failed_database_switch_is_retired_by_a_reconnect_and_a_disconnect` |
| `src/ui/app/tests/gate.rs` | 501 | 12 tests: `the_override_toggle_asks_once_and_sends_allow_write_for_that_run_only` … `the_status_says_cancelling_until_the_worker_answers` |

59 tests moved, 59 tests present; each test kept its leading `// …` comment and its `#[test]` attribute.

## How it was done

- Extracted the ranges with `sed` from the pre-move `app.rs` — byte-for-byte, no rewriting.
- Each topic file starts with `use super::*;` and nothing else: `tests/mod.rs` keeps `use super::*;`
  from `app.rs`, so the app's own imports reach the topic files through it. No visibility had to be
  widened — a child module sees its ancestors' private items, so no `pub(super)` was needed and none
  was added.
- Built and committed per file: `6cba015` mod.rs+run.rs, `e9370d1` connection.rs, `0855fdf` panels.rs,
  `d74a018` gate.rs.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt`: no changes left (working tree clean afterwards).
- `cargo clippy --all-targets -- -D warnings`: clean, no warnings.
- `cargo test -q`: `test result: ok. 512 passed; 0 failed; 4 ignored` (+ 43 ignored integration, 2 passed
  example) — identical to the baseline taken before the first edit: `512 passed; 0 failed; 4 ignored`.
- Test names before/after: 59 vs 59, `diff` of the sorted name lists is empty.
- Normalized diff (leading whitespace stripped) of moved content vs the original module: identical except
  two `assert!`/`let … else` chains rustfmt re-joined after de-indenting. No `#[allow(..)]` anywhere.

## Left open

- rustfmt's `reorder_modules` sorted the four `mod` declarations in `tests/mod.rs` alphabetically
  (`connection, gate, panels, run`) instead of the brief's order; `cargo fmt` clean wins.
- Nothing else: no test body, helper or doc line changed; boundaries respected (only `src/ui/app.rs`
  and new files under `src/ui/app/tests/`).

KANBAN-DONE P-34
