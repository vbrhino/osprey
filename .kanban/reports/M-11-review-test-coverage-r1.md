# M-11 review — test-coverage, round 1

Checked: `git diff build...HEAD` (only `src/ui/connect.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` are clean; 7 tests in `ui::connect` pass.

## Coverage per acceptance criterion

| AC | Test | Fails on a plausible bug? |
|---|---|---|
| blank/whitespace host, port 0, blank user, each with its own message | `a_blank_host_is_rejected`, `port_zero_is_rejected`, `a_blank_user_is_rejected` | yes (missing trim, missing check, swapped message) |
| empty password accepted | `an_empty_password_is_accepted` | yes |
| `new()` defaults | `new_starts_from_the_local_defaults`, `default_builds_the_same_form_as_new` | yes |
| Connect returns `Some` only when valid, error in red | overseer; `no_press_submits_nothing` covers the no-press frame | yes |
| empty database field gives `database: None` | **none** | — |

## Findings

- `src/ui/connect.rs:101` — the AC "an empty database field gives `database: None`" has no test. The mapping (empty or whitespace → `None`, otherwise trimmed `Some`) sits inline in `show`, which is exempt, so nothing would fail if it were dropped (`Some("")` reaching the driver), lost its `trim` (`"  "` → `Some("  ")`), or stopped trimming the kept value. It is pure logic, not drawing: extract it, e.g. `fn database_from(text: &str) -> Option<String>`, and test `""`, `"  "` → `None` and `" db "` → `Some("db")`.
- `src/ui/connect.rs:216` — `egui::__run_test_ui` is egui's hidden doc-test helper. It is not public API, so an egui upgrade can remove or change it and break this test for reasons unrelated to the form. This is minor and does not block on its own; once the database helper is extracted, consider whether `no_press_submits_nothing` is still worth that dependency.

VERDICT: rework
KANBAN-DONE M-11
