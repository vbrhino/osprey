# M-04 — implement report, round 4

Rework finding: `numeric_keeps_the_stored_scale` had no scale-0 negative case.

## Changed

- `src/model/cell.rs` (only file touched)
  - test `numeric_keeps_the_stored_scale`: added `(Numeric::new_with_scale(-123, 0), "-123")`
  - its comment above now names the bug it catches: a negative value keeps its sign whether its
    whole part is -123 or 0
  - no production code changed: `write_numeric` already takes the sign from `value()` and prints
    `int_part().unsigned_abs()`, so the case passes as-is (without the abs it would print `--123`)

Commit on `kanban/M-04`: `3e51845 M-04: cover a negative numeric with scale 0` (not pushed).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt` — no changes
- `cargo clippy --all-targets -- -D warnings` — Finished `dev` profile, no warnings
- `cargo test -q` — 20 passed, 0 failed, 1 ignored (workspace-wide; cell.rs tests all green)

## Open

Nothing. All acceptance criteria and the overseer ruling are covered by tests in this file.

KANBAN-DONE M-04
