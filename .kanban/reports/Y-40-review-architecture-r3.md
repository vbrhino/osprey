# Y-40 review — architecture (r3)

Checked against 7f5a7a0. fmt, clippy -D warnings and the full test run pass.

- grid.rs per-frame formatting — fixed. `Forms::of` builds `shown_text`/`moment_text` once per cell. A cheap `needs_form` check (`is_canonical`, `moment_like`, `opens_document && multi_line`) lets plain cells draw from the set's own bytes. A test counts 100 builds for 100 visible cells over several frames. `column_widths` only runs on result arrival and on autofit. Forms are cleared on result change, format change and unpin.
- value_view.rs `cached` — fixed. One `Entry` per pane scope, replaced when the cell or its bytes change. Nothing accumulates.
- value_view.rs `show_json` objects — fixed. `MAX_OBJECT_FIELDS` (1000) caps objects with a "… N more fields" note, matching arrays.
- No new defect seen. The `Form.from` key (address, length) is safe because the forms are cleared on every result change.

VERDICT: accept

KANBAN-DONE Y-40
