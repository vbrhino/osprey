# A-17 implement r1

## Changed
- `src/ui/run_gate.rs`: dialog shows the whole script in a scrollable area (max 260 px) instead of the first 10 lines; a counts line ("N lines, B batches") sits above it. `SHOWN_LINES`/`shown_lines` removed. Test `dialog_cuts_the_script_at_ten_lines` replaced by `dialog_shows_the_whole_script_and_its_counts` (writes on line 3 and in a later GO batch both present).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open
- Both writes are visible by scrolling the full script, not as a separate refusal list (`sql/readonly.rs` untouched; public signatures unchanged).
- Counts are lines and GO batches; no statement count (the dialog has no engine kind, per the binding `ConfirmDialog::new` signature).

KANBAN-DONE A-17
