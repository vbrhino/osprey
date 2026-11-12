# F-20 review — test-coverage (round 2, re-review)

`cargo test -q` passes (1201 + others). Round-1 findings:

1. `find_ignoring_case` / OpenHit path — mostly fixed: unit test covers case, first occurrence (char index with `é`), absent, empty; `opening_a_hit_asks_for_its_definition_and_stops_the_search` covers the Definition command, `definition_find` set and cleared, search ended; `reveal_puts_the_cursor_at_the_character` covers the editor side. **Residual:** nothing ties the two halves. src/ui/app/panels.rs:~362-368 (`tab.editor.reveal(index)` after `set_text`) is not asserted: delete the call, or pass the wrong index, and every test still passes. The app test checks only `editor.text` and `definition_find == None`. Add an assertion that the editor holds the reveal target (e.g. a `#[cfg(test)]`/`pub(crate)` accessor on `Editor::reveal`) equal to the index of `needle` in the arriving text, in `opening_a_hit_asks_for_its_definition_and_stops_the_search`. This is the card's "opens the definition at the match".
2. Streaming / failure / stale ids — fixed (`everywhere_hits_stream_in_a_failure_is_told_and_a_stale_answer_is_dropped`: hits accumulate across databases, `b: denied` shown, stale id dropped after a restart, nothing asked after last db). Profile-id mismatch still untested; non-blocking.
3. Scope fallback — fixed (current database without "All databases"; "All" before the tree is listed shows the notice). "No database at all → nothing sent" untested; non-blocking.
4. Live test — fixed (column hit with `column`, view and function kinds). Multi-database live check absent; non-blocking, unit test covers per-database streaming.
5. Palette — fixed (Esc → `CancelSearch`, empty/no-hit Enter → nothing, search keeps the palette open, scope flag reaches `Search`, click → `OpenHit`, column/name labels, `HIT_LIMIT` cap and notice). Cancel *button* click untested; non-blocking (same action as Esc).
6. `search_query` / `catalog::search` mapping — unchanged, was already judged acceptable.

No new defects from the fix commit's tests.

VERDICT: rework

KANBAN-DONE F-20
