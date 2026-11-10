# P-12 review — architecture (r2)

Re-review of the r1 findings against `a6c6759`. The diff is still only `src/ui/grid.rs` plus the forced `None` args in `src/ui/app.rs`, and the public signatures are unchanged. `cargo fmt --check`, `clippy -D warnings` and `cargo test` pass (290 passed).

## r1 findings

- **Ctrl+C never fired: fixed.** `take_copy` (`grid.rs:224`) now consumes `egui::Event::Copy`, which is what egui-winit sends for `command_only()+C`. Ctrl+Shift+C still arrives as a key and is checked first. A focused `TextEdit` keeps its own copy (`!text_edit_focused()`), so the editor is not robbed. `clipboard_shortcuts` stays on app-wide. The test `copy_the_cell_answers_the_copy_event_and_leaves_null_empty` drives the real input path.
- **Shared selection id / split ownership: fixed.** A `Some` caller now owns the selection and nothing is stored (`if selected.is_none()` around `insert_temp`). The shared id for `None` callers is documented as intended behaviour on `show_grid`. That matches the r1 alternative and is enough within this card's scope.
- **Column not scrolled into view: fixed.** The moved cell's rect goes to `ui.scroll_to_rect` inside the horizontal `ScrollArea`, next to `scroll_to_row`.

No new defects in this facet. There are no new abstractions: `take_copy` is a private helper, and the test `frame` helper is test-only.

VERDICT: accept
KANBAN-DONE P-12
