# F-10 implement r2

## Changed
- `src/model/plan.rs`: tests only plus `.to_string()` instead of `format!("{}")` (code-guidelines). Replaced the weak properties test with: grant fallback chain + DOP + CE version parsed from XML (findings 1, 2); parsed properties reach every `PropertyRow` incl. estimated rows (3); changed object / changed warning marks the pair (4). Dropped the fixture-restating operator-count assert (10).
- `src/ui/app/plan_compare.rs`: `show_compare` now announces unpaired statements ("N statements against M: only the first K are compared") (7); `compare_with_path` is `pub(super)` for tests.
- `src/ui/app/tests/plan.rs`: tab-vs-tab compare incl. unreadable document skipped (5); unreadable file keeps the open comparison and sets `plan_error` (6); unpaired-statements note (7); comparison cleared on tab switch and new run (8); Close button returns to the plain plan (9).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (1156 passed).

## Open
- `show_compare_menu` still pairs `tabs.saved()` titles with `tabs.ids()` per frame (architecture/code-guidelines noted, non-blocking): a title accessor needs `src/ui/tabs.rs`, outside the boundaries. The menu filter itself is untested; the tab path is covered via `compare_with_tab`.
- `architecture.md` lacks `Plan.properties`, `PlanDiff`, `diff_plans`, `show_compare` (close-out doc).

KANBAN-DONE F-10
