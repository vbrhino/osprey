# P-22 review — code-guidelines (r1)

Checked `git diff build...HEAD` (src/store/tabs.rs only). `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q`: all pass.
Brief has no `## Standards` section; judged against its idiom list and sibling store files.

Findings: none.

- Borrows `&[SavedTab]` and params; no clones.
- `unchecked_transaction` is needed because `conn()` yields `&Connection` and the methods take `&self`.
- `row_to_tab` mirrors `row_to_starred` / `row_to_entry`.
- No dead code, no `#[allow]`.

VERDICT: accept

KANBAN-DONE P-22
