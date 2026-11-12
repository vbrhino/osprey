# U-03 review — test-coverage, round 2

Previous findings:
1. Restart test — fixed: `panels_folded_in_the_store_start_folded` builds the App on a seeded store; asserts both panels' strips/buttons (catches ignored or swapped names).
2. Dragged width — fixed: `a_folded_panel_unfolds_at_the_width_it_was_dragged_to` drags (asserts >40px change), folds, unfolds, checks width.
3. Other panel untouched — fixed: neighbour width asserted after fold.
4. Pseudo-row collision — low risk, not raised again.
5. Save-error branch — fixed: `a_fold_that_cannot_be_stored_still_folds_and_says_why`.

New defects from the fixes: none. `cargo test --lib layout` 9 passed; clippy clean.

VERDICT: accept

KANBAN-DONE U-03
