# S-02 implement r1

## Changed
- `src/ui/filter_bar.rs`: `show_filter_bar(.., search: Option<&mut String>)`; `Some` draws MAGNIFYING_GLASS + text box (hint `Search all fields`) before the chips, Enter returns `Apply`; bar draws even without filters when search is `Some`; `None` unchanged. New test `enter_in_the_search_box_asks_to_apply_with_the_text_set`.
- `src/ui/app/view.rs`: caller passes `None`.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (9 filter_bar tests pass).

## Open
Nothing.

KANBAN-DONE S-02
