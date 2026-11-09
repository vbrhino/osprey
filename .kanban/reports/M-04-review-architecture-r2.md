# M-04 review — architecture (r2)

Scope check: `git diff build...HEAD` still touches only `src/model/cell.rs`. The `write_cell` signature matches `architecture.md`. No dependency, `mod.rs`, `lib.rs` or `Cargo.toml` change, and no threading code. `cargo fmt --check`, `clippy --all-targets -D warnings` and `cargo test` all pass.

r1 findings:
- The per-cell `String` from chrono `DelayedFormat` and `offset.to_string()` is resolved. Dates, clock, fraction and offset are now written field by field with `write!` into `out`. The `FromSql` conversions are arithmetic only. `Numeric` writes through its `Debug` `write!`, which does not allocate.
- The generic `write_chrono` with its higher-ranked trait bound (HRTB) and closures is resolved. It is replaced by one plain function per type, sharing `write_day`, `write_clock`, `write_fraction` and `write_offset`.

## Findings

None in this facet.

## Outside this facet (for the functional / test-coverage reviewers)

- `src/model/cell.rs:94` — `datetime` truncates nanoseconds to milliseconds. tiberius converts 1/300 s ticks as `ticks * 1e9 / 300` (`tiberius-0.13.0/src/tds/time/chrono.rs:67`), so 2 ticks become 6 666 666 ns and print as `.006`. SQL Server and SSMS show `.007`; `datetime` values always end in .000, .003 or .007. Rounding to the nearest millisecond (`(nanos + 500_000) / 1_000_000`, with carry) would match SSMS.

VERDICT: accept
KANBAN-DONE M-04
