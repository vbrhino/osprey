# M-04 review — code-guidelines, round 2

Scope: commit 437ebde, checked against the round 1 findings. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` (24 passed) are all clean. The file has no `#[allow(..)]` and no `.format(` calls.

## Round 1 findings

- Date and time cells allocated through chrono's `DelayedFormat` (old lines 38-73): **fixed.** `write_day`, `write_clock`, `write_fraction` and `write_offset` now write each field straight into `out` with padded `write!` calls. No temporary `String` is built and no pattern is parsed.
- The `Binary` arm did its own `Some`/`None` match (old lines 25-31): **fixed.** `write_binary` now takes `Option<&[u8]>` and returns `bool`, the same shape as the other helpers. Every arm of `write_cell` is now a single call.

The fix introduces no new defect in this facet.

## Outside this facet (for the functional reviewer)

- `src/model/cell.rs:118,192` — `write_datetime2` and `write_fraction` still drop trailing zeros. The updated acceptance criterion asks for exactly as many fraction digits as the scale, so `datetime2(7)` should print `.1234500` and scale 0 should print no dot. Exact digits would also need the column's scale, which `NaiveDateTime` does not carry. No test asserts `1234500`.

VERDICT: accept
KANBAN-DONE M-04
