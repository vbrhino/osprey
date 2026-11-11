# R-28 implement r2

## Changed (review findings, test-coverage rework)
- `src/ui/index_tree.rs`: test `the_caret_is_named_by_what_a_click_does` — kittest finds `Expand`, click, finds `Collapse`.
- `src/ui/app/tests/accessibility.rs`: fixture gains a closed profile; walk asserts `Not connected` and `Filter` besides `Read only`, `Connected`.
- `src/ui/theme.rs`: test `icon_label_is_named_and_says_its_name_on_hover` pins the hover text.
- `src/ui/conn_tree.rs`: plug branch flattened to one `icon_label` call (code-guidelines taste).
- Not changed: `Sense::click` on `icon_label` — the fixed 3-argument signature leaves the caret no other way to be clickable; `key_tree.rs`/`explorer.rs` untouched on purpose (no glyph-only labels). `architecture.md` is overseer-owned: it still lacks the `icon_label` signature.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (971 passed).
- UAT suite from the brief: 8 passed.

KANBAN-DONE R-28
