# N-02 review — test-coverage (r2)

Checked on 5ca5939: `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` are all green. Mutation probes ran in a scratch copy, not in the repo.

## r1 findings

- `set_text` with a stale egui cursor: **fixed**. `set_text` now marks the cursor stale, and the next `show()` removes the old `TextEditState`. `set_text_loads_the_whole_buffer` drives `show()`: focus, Cmd+A, `set_text`, Ctrl+Enter. Probe: with `self.stale_cursor = true` removed, that test fails.
- Run ignores the selection: **fixed**. The selection is read from `TextEditState` at the start of the frame, before the click can surrender focus. `a_selection_runs_whichever_trigger_is_used` sends a Shift+Down selection through both Ctrl+Enter and Run. Probe: with Run sending `self.text.trim()`, that test fails.
- Hint asserted against the `HINT` constant: **fixed**. The test now asserts the literal text from the AC. Probe: with `HINT` changed to "Cmd+Enter", it fails.

## New defects from the fix

None found in this facet. The blank-buffer test now covers both the button and the shortcut through `show()`.

VERDICT: accept
KANBAN-DONE N-02
