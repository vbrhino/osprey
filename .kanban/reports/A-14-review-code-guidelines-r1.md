# A-14 review — code-guidelines (r1)

Checked: `git diff build...HEAD` (8 files, test-only renames), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (all green), acceptance grep (empty).

Findings:
- none actionable. No new clones, allocations, dead code or `#[allow]`; changes are literal renames plus rustfmt re-wraps of calls that grew past line width.
- note (not a defect): card text says `<client>` → `Shop`; the diff uses `example`. Neutral and consistent, so no guideline issue.
- note: `src/ai/runner.rs:426` is already `#[cfg(all(test, unix))]` (untouched by this diff), so the OS gating requirement is met.

VERDICT: accept

KANBAN-DONE A-14
