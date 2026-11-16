# Y-37 review — test-coverage (r1)

Ran `cargo test --lib console_strip`: 6 pass.

## Findings

1. src/ui/app/tests/console_strip.rs:75 — AC1 "the grid starts directly below it" has no test. `a_key_tab_draws_one_strip_and_no_editor` checks strip text and no editor, never the grid's position. A leftover empty panel or gap between strip and grid would pass. Assert the results/grid top sits at the strip's bottom (or within a margin).
2. src/ui/app/tests/console_strip.rs:100 — AC2 typing is tested only on the index tab (`typing_in_an_unfolded_index_tab…`). The key tab is only clicked, never typed into. `sync_table` frees only Index and Table tabs, so a typed key tab stays `Key` with `console_folded=false`. Nothing pins what typing does there: free tab, per the card, or an open editor. Add a key-tab typing test; a Key edit that refolds or loses the buffer would go unnoticed.
3. src/ui/tabs.rs:152 — no test for "fold state is per tab". Missing cases: unfold tab A, switch to B (a fresh key tab folded) and back (A still unfolded); a second generated tab opens folded while the first is unfolded. A global flag instead of a per-tab one would pass every current test.
4. src/ui/tabs.rs:152 — `folds_console` gets no direct test. Its `matches!(source …)` guard, "a free tab never folds whatever the flag says", is reached only through the index typing test. No test has a Free tab with `console_folded = true`. Since `sync_table` turns Index into Free without clearing the flag, removing the guard would still pass if the index test only asserted on `index().is_none()`. It does also assert no `CONSOLE` label, so it is partly covered; the Key→Free path has none.
5. src/ui/app/tests/console_strip.rs:121 — the index test never exercises an index tab after Apply or a filter change. The UAT clicks Apply and then expects the strip to still be there (`tests/uat/es.rs`), but no kittest checks that regenerating the request keeps the tab folded or an unfolded tab unfolded. A re-open of the same index while unfolded is also unchecked.
6. src/ui/app/tests/console_strip.rs:99 — `clicking_the_strip_unfolds_the_editor` asserts `tabs.active().editor.text`, which is state, not what the editor shows. AC2 says "shows the editor with the full text". Assert the editor node's value (as the index test does for labels), and use a multiline index request so that "full text" differs from the strip's first line.
7. src/ui/app/tests/console_strip.rs:52 — the `console()` helper calls `show_console` with no harness. The long-command test then checks painted text with ad hoc width assumptions (`starts_with("HGETALL shop:cust")`). It is brittle against font or width changes but still catches a missing elide; low priority.

No test covers the `THREE-line`/empty-command edge (`lines().next().unwrap_or_default()` on an empty buffer). Low.

VERDICT: rework

KANBAN-DONE Y-37
