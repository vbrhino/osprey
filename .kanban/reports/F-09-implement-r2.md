# F-09 implement r2

## Changed
- `src/ui/app/plan_file.rs`: `forget_closed_plans` prunes the XML of closed tabs; `save_plan_to` borrows the documents (no clone); `decode` returns `Cow<str>` (no double copy) and rejects UTF-16 with a trailing odd byte; `Dialog` doc fixed (tests now use the seam).
- `src/ui/app.rs`: `show_plans` takes the owned `Vec<String>` and keeps it via `into_bytes` (no second copy); `ui()` calls `forget_closed_plans`.
- `src/ui/tabs.rs`: new `Tabs::ids()` (one-line accessor, outside the card boundary; needed to know which tabs are closed since `Tabs::close` is internal to the tab strip).
- `src/ui/app/view.rs`: blank line before `show_menu` doc.
- `src/ui/app/tests/plan.rs`: new tests — every encoding (UTF-8 BOM, UTF-16 BE) opens in an added tab, existing tab untouched, error cleared; not-a-showplan/binary/odd-UTF-16 give a message and no tab; multi-document save (`-2`, `-3`, byte-exact); failed save sets error, good save clears it; `plan_is_savable` false cases; closing a tab drops its documents; dropped files (case-insensitive extension, non-plan ignored, one tab per plan); dialog seam (cancel does nothing, chosen path used).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (1129 passed, 0 failed).

## Open
- `Tabs::ids` touches `src/ui/tabs.rs`, outside the stated boundaries and beyond the architecture's listed signatures; alternative is a field on `Tab`, which is a larger edit there.

KANBAN-DONE F-09
