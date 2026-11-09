# M-11 review — test-coverage, round 2

Checked: `git diff build...HEAD` (only `src/ui/connect.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` are clean (63 passed).

## Round-1 findings

- Database AC untested → fixed. `database_from` (`src/ui/connect.rs:9`) is now a pure helper. `a_blank_database_field_asks_for_the_login_default` fails if the helper returns `Some("")` or skips the blank-check trim. `a_database_name_keeps_its_inner_spacing` fails if it stops trimming the outer padding or collapses the inner spaces.
- `egui::__run_test_ui` → fixed. `no_press_submits_nothing` now uses the public `Context::run_ui` and `drop_without_applying_deltas`.

## Coverage per acceptance criterion

| AC | Test |
|---|---|
| blank/whitespace host, port 0, blank user, each with its own message | `a_blank_host_is_rejected`, `port_zero_is_rejected`, `a_blank_user_is_rejected` |
| empty password accepted | `an_empty_password_is_accepted` |
| `new()` defaults | `new_starts_from_the_local_defaults`, `default_builds_the_same_form_as_new` |
| Connect returns `Some` only when valid, error in red | overseer; no-press frame: `no_press_submits_nothing` |
| empty database gives `None` | `a_blank_database_field_asks_for_the_login_default` |

## Findings

None blocking.

VERDICT: accept
KANBAN-DONE M-11
