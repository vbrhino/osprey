# A-17 review — test-coverage (r1)

Ran `cargo test -q`: 16 passed.

- src/ui/run_gate.rs:~395 (`dialog_shows_the_whole_script_and_its_counts`) — AC1 (writes on lines 3 and 40 both visible) is covered: UPDATE on line 3, DELETE on line 40, both asserted in the drawn text; would fail on a re-introduced line cut. OK.
- src/ui/run_gate.rs:~99 `counts` / `plural` — only the plural branch ("41 lines, 2 batches") is asserted. The singular branch (`1 line, 1 batch`) and the `es` vs `s` rule are untested; a bug such as "1 lines" or "2 batchs" in the singular/zero path passes. Add a pure-helper test (`counts("SELECT 1") == "1 line, 1 batch"`). The helpers are pure, so the UI exemption does not apply.
- src/ui/run_gate.rs:~99 `counts` — batch count comes from `split_batches`, which expands `GO n` repeats (and drops `GO 0`). No test pins whether the shown count means "batches in the text" or "batches that run". A `GO 3` script would show 3 batches for 1 block; behaviour unasserted either way.
- Same test asserts the 41-line / 2-batch string only via an exact match on one label; fine, but the dialog has no test that the counts label sits beside the script for the non-Write kinds (`Override`). Minor.

VERDICT: rework

KANBAN-DONE A-17
