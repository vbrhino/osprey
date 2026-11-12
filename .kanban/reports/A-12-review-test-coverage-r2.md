# A-12 review: test-coverage (r2)

`cargo test -q`: 1229 passed. The four touched tests pass.

## r1 findings

1. Money rounding: addressed via the alternative r1 offered. No input with a float tail is tested, but the implementation is shortest round-trip and the test comment now states that contract. `123456789.1234`, `0.0001` and `-19.9999` pin the 4-decimal output. Acceptable.
2. Trailing zeros (`100` vs `100.0000`): money and float share the `F64` path, so a trailing-zero rule cannot be told apart at `write_cell`. `100.0 -> "100"` is pinned in the float test, so the behaviour is explicit and not contradicted. Acceptable.
3. Float boundaries: fixed. `1e15`, `1e16`, `0.0001`, `0.00001`, `-1e300` and F32 `0.1` are now asserted.
4. Guard against prior `.0` text: fixed. `whole_float_keeps_the_text_before_it` covers a non-empty `out`, and `write_float` now slices from `start`.
5. 3 000-byte binary: fixed. The test compares the full expected string, so tail corruption fails it.
6. Grid truncation: no test and no implementation in this diff. Not a new defect, and the AC names only the export.
7. `numeric_at_money_maximum_is_exact`: removed.

No new defects from the fixes. The `write_float` doc matches the tested thresholds (1e16 up, below 1e-4).

VERDICT: accept

KANBAN-DONE A-12
