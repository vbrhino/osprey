# P-20 review — code-guidelines (r1)

Checked: `git diff build...HEAD` (only `src/ui/plan_view.rs`). `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test plan_view` 9/9 pass. No `#[allow]`, no dead code, no needless clones (the one `font_id.clone()` is required by `TextFormat`).

Findings (non-blocking, taste):

- src/ui/plan_view.rs:~118 — doc of `rows_are_off` says "a tenth or less", code uses strict `actual < estimated / ROWS_OFF_BY` — doc and code disagree at exactly 0.1×; the card says "< 0.1×", so fix the doc ("fewer than a tenth").
- src/ui/plan_view.rs:~92 — `format!("  actual {} rows", actual)` uses positional arg while the neighbouring calls use inline `{object}` / `{WARNING}` — inconsistent; use `{actual}`.

VERDICT: accept

KANBAN-DONE P-20
