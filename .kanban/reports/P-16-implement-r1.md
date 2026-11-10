# P-16 — implement report (round 1)

## Changed files

- `src/ui/editor.rs` — the card.
  - `EditorAction { Run(String), Explain { sql, actual }, GoToDefinition { schema, name } }` and
    `Editor::show(&mut self, ui, catalog: &[CatalogObject]) -> Option<EditorAction>`, exactly as in
    `.kanban/architecture.md`.
  - Shortcuts consumed before the `TextEdit`: Ctrl+Enter → `Run`, Ctrl+Shift+L → `Explain { actual:
    true }` (matched before Ctrl+L, which gives `actual: false`), F12 → `GoToDefinition` with
    `complete::identifier_at` at the cursor, Ctrl+Space → open the popup.
  - Completion popup: `Completion { range, selected }` kept on the `Editor`; candidates from
    `complete::complete` (max `LIMIT = 12`) recomputed every frame, so typing filters live; the
    selection resets when the word range changes. Drawn as an `egui::Area` in `Order::Foreground`
    at the cursor rect (`galley.pos_from_cursor` translated by `galley_pos`), one row per candidate
    with its detail, the selected one strong.
  - Up/Down move the selection (clamped), Tab/Enter accept, Esc closes. Those keys are taken out of
    the input with a no-modifiers matcher before the `TextEdit`, so Enter with the popup open never
    inserts a newline and Shift+Enter still does.
  - Accepting replaces the range `complete` returned (`apply_candidate`, char indices, clamped and
    order-tolerant) and sets the cursor with `TextEditState::cursor.set_char_range` + `state.store`,
    so it lands behind the inserted text.
  - `Explain` button next to `Run`; `run_request` became `request_sql` and now also feeds Explain.
  - 27 tests in the module at the bottom: the 13 existing ones kept (updated for the new signature),
    14 new ones for the shortcuts, the popup opening/filtering/limit, accept-without-newline,
    selection movement and clamping, cursor placement, and Esc.
- `src/ui/app.rs` — the compile fix only: `self.editor.show(ui, &[])` and
  `if let Some(EditorAction::Run(sql)) = asked.inner { self.run(sql) }`. The plan and definition
  requests are left for the cards that own them.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy clean (no warnings, no `#[allow]`), `458 passed; 0 failed; 4 ignored` for the lib,
`2 passed` for the examples, `43 ignored` in `tests/` (the live-target tests).

Committed on this branch: `ae45b6d P-16: completion popup, Explain and F12 in the editor`. Not pushed.

## Notes for the reviewers

- egui lays out a `TextEdit`'s galley before the events of the frame reach it, and a fresh label is
  only painted the frame after it is created. The tests therefore assert on a settle frame
  (`settle`/`focus_and_type` helpers); without it the shapes show the previous frame's text.
- The popup list is drawn directly, without a `ScrollArea`: inside the editor panel a `ScrollArea`
  clipped the list to ~10 of the 12 candidates. `Area::constrain(true)` keeps the 12-row popup on
  screen.
- Candidates are not clickable — the acceptance criteria name keys only, and clicking would need the
  focus-surrender dance egui's own completion popup does. Clicking anywhere outside the editor does
  close the popup (focus lost).
- Esc closes the popup, but egui's focus handling also surrenders keyboard focus for an unmodified
  Escape before the editor sees the frame; the user has to click the editor to type again. Not
  visible in the acceptance criteria, flagged for the functional review.
- `complete` (P-15) does not treat digits as part of a word, so typing a digit filters on the empty
  word. The editor's "typed a word character" predicate matches the engine's (`alphabetic`, `_`,
  `#`) so the two agree about what a word is.
- The app passes an empty catalog: it has no catalog cache yet (P-18), and Explain / GoToDefinition
  are carried out by P-21 and P-18.

KANBAN-DONE P-16
