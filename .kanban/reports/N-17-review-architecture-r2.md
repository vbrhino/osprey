# N-17 review — architecture (r2)

Scope: `git diff build...HEAD` touches only `src/ui/profiles.rs`. Public signatures match `architecture.md`. No threads, blocking, store or keychain calls. `cargo fmt --check`, `clippy -D warnings` and the tests (19 in `profiles`) pass.

r1 findings:
- `ProfileAction` Debug leak: fixed. `Debug` is now hand-written and redacts the password (`profiles.rs:30-43`), the same way `ConnConfig` does, and a test covers it.
- Delete discarding an open form: fixed. `Delete` is enabled only when no form is open or the open form shows the selected profile. `ask_delete` then sets the confirmation on the open form instead of replacing it.

## Findings

- `src/ui/profiles.rs:197` (minor, non-blocking): the doc of `open_form` says "without a delete confirmation", but the function takes `confirm_delete` and `ask_delete` calls it with `true`. The doc no longer matches the code.

VERDICT: accept

KANBAN-DONE N-17
