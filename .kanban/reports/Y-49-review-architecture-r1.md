# Y-49 review — architecture, round 1

Scope: `git diff build...HEAD` = `tests/uat/sql.rs`, `tests/uat/support.rs` only. No app code, Cargo.toml, lib.rs or mod.rs touched. `architecture.md` does not exist in the worktree, so there are no named signatures to check; `click_row` is a new `pub` helper in the file the card allows. `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` are clean. Threading rules do not apply (test harness only).

Findings:

- `tests/uat/support.rs` `click_row` — duplicates the find-then-click loop of `click`/`until_labelled`, plus its own settle check. Acceptable: `click` needs a label match and this needs a name-behind-glyph match, so reuse would mean a predicate parameter. Not worth a rework; optional later cleanup if more tree rows are named this way.
- `tests/uat/sql.rs` `open_orders` / `browsing_...` — `wait_for("sales")` and `wait_for("orders")` still match by substring (`sees`), so they would also pass on a longer name such as `sales_orders`. Harmless on the seeded data, because `click_row` is exact and fails loudly. Taste only.

No defects in this facet. Scope is held, no needless abstraction (one private predicate, one helper, one unit test).

VERDICT: accept

KANBAN-DONE Y-49
