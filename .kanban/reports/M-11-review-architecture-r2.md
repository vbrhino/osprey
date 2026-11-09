# M-11 review — architecture (r2)

Scope check: `git diff build...HEAD` touches only `src/ui/connect.rs`. `ConnectForm` is back to the fixed shape (`pub cfg`, `pub error`), and `validate`, `new` and `show` match `architecture.md`. The code is UI-only: it does not block, has no channels and has no shared state. `cargo fmt --check`, `clippy -D warnings` and `cargo test` are green (63 passed).

Status of the r1 findings:
- **Private `database` field:** resolved. `cfg` is the single source of truth, and `show` uses a frame-local buffer.
- **`egui::__run_test_ui`:** resolved. The test now uses the public `Context::run_ui`.

## Findings

- `src/ui/connect.rs:106` (minor, no rework): on a frame without a press, `cfg.database = Some(database)` stores `Some("")` for an empty box. So after the first frame, `form.cfg.database` is `Some("")`, not `None`.
  - **Why it matters:** the returned value is still correct, because a submit maps the box through `database_from`, and the field doc limits validity to that value. But a caller that reads `form.cfg` between submits sees a database with no name, e.g. `display_name()` gives `sa@localhost:1433/`.
  - **Fix:** `self.cfg.database = (!database.is_empty()).then_some(database);`. This keeps typing untrimmed and gives `None` when the box is empty.

VERDICT: accept
KANBAN-DONE M-11
