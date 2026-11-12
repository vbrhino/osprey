# A-12 review: test-coverage (r1)

Ran `cargo test -q`: green. Diff reviewed: `git diff build...HEAD` (src/model/cell.rs only).

## Findings

1. src/model/cell.rs:~403 (`money_from_the_driver_prints_its_four_decimals`) — AC1 says "rounded to 4 decimals", but no test feeds a value with a float tail (e.g. `0.1+0.2`, `123456789.12340001`) and expects it rounded; the implementation (`write_float`) does no rounding either. Tests only use values whose shortest form is already <=4 decimals, so a missing rounding step is never caught. Add a case with a >4-decimal input and the expected rounded output (or state the criterion is met by shortest-roundtrip and test that tail-free decoded values like `x/10^4` stay clean).
2. src/model/cell.rs:~403 — scope says money "with 4 decimals"; no test pins trailing zeros (`100.0` money -> `100.0000`?). `floats_use_an_exponent_when_extreme` asserts `100.0` -> `100`, so money 100 renders `100`. Whichever is intended, the money test never exercises a whole/short money value, so the contradiction is untested. Same F64 path serves money and float; the money test is effectively a float test and would pass unchanged if money handling were removed.
3. src/model/cell.rs:~385 — float boundaries untested: switch to exponent at 1e16 (`1e15` -> `1000000000000000`, `1e16` -> `1e16`) and 1e-5 (`0.0001` is covered via money only; `0.00001` -> `1e-5` not). A wrong threshold passes every current test. Also untested: F32 extreme (`1e30f32`, F32 `0.1` shortest rather than f64 widening), negative exponents with sign (`-1e300`), `-0.0`, NaN/inf, and the `out.len() > start + 2` guard (appending to a non-empty `out` whose prior content ends in `.0` — all tests use a fresh `String`).
4. src/model/cell.rs:~366 (`binary_prints_uppercase_hex_in_full`) — covers AC2 only at `write_cell`; fine, but asserts length + prefix only, not the tail (old `ends_with("FF")` dropped). A bug that drops/corrupts bytes past 1024 with correct length would pass. Assert the last bytes (3000 % 256 = 184 -> last byte `B7`) or compare against a full expected string. Empty `Binary(Some([]))` -> `0x` also untested.
5. Scope bullet "the grid truncates for display only" has no test and no implementation visible in this diff: the old 1024-byte cut was removed from the model, nothing re-adds a display cut. If the grid should truncate, that is untested (pure helper, not exempt); if not, the scope line is unmet.
6. src/model/cell.rs:~416 (`numeric_at_money_maximum_is_exact`) — not an acceptance criterion and asserts existing `Numeric` behaviour untouched by this diff (out of scope: "anything the acceptance criteria do not name"); catches no bug introduced here.

VERDICT: rework

KANBAN-DONE A-12
