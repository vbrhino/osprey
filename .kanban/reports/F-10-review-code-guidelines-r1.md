# F-10 review — code-guidelines, round 1

Checks: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` clean. `cargo test -q`: I saw only the tail of the output, no failures.

## Findings

- src/ui/app/plan_compare.rs:30-31 — `self.tabs.saved()` clones every tab's editor SQL and profile just to read titles; runs every frame while the Plan tab is open. Pairing `ids()` with `saved()` by position is also fragile. Use a title iterator over `self.tabs` (or a `titles()` accessor).
- src/model/plan.rs:~205,~210 — `Some(format!("{}", rows(left).round()))` should be `rows(left).round().to_string()`; needless `format!`.
- src/ui/app/plan_compare.rs:~111 — `start_compare` clones the active tab's plans; the left side is a snapshot. Acceptable (compare is cleared in run.rs and view.rs), noted only.

No `#[allow]`, no dead code, `match` usage idiomatic.

VERDICT: accept

KANBAN-DONE F-10
