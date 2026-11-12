# F-20 review — test-coverage (round 3, re-review)

`cargo test -q` passes.

- Round-2 residual (reveal wiring) fixed: `opening_a_hit_asks_for_its_definition_and_stops_the_search` now asserts `editor.revealing() == Some(10)` on `SELECT 'é needle'` — char index (a byte index would be 11), so deleting the `reveal` call or passing a wrong/byte index fails the test. `revealing()` is `#[cfg(test)]` only.
- No new defects; the fix touches only that test and the test-only accessor.
- Non-blocking leftovers unchanged: profile-id mismatch, "no database → nothing sent", Cancel button click, multi-database live check.

VERDICT: accept

KANBAN-DONE F-20
