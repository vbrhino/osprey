# T-03 report

## Changed
- `tests/uat/support.rs`: `Uat::start` logs `{scenario, start}`, `shot` appends `{scenario, step, file}` (file relative to `target/uat`) to `target/uat/steps.jsonl`, `Drop for Uat` logs `{scenario, passed: !thread::panicking()}`.
- `examples/uat_report.rs` (new): reads the log, writes `target/uat/report.html` — dark, relative image paths, no network, inline CSS; failed scenario badged and its last screenshot highlighted; a rerun (`start`) replaces the earlier entry. One unit test (`cargo test --example uat_report`; Cargo.toml untouched, so not in plain `cargo test`).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.
Live: `cargo test --test uat -- --ignored --test-threads=1` (11 passed) then `cargo run --example uat_report` → 11 scenarios.

## Open
- Failure is shown by the last screenshot taken before the panic.

KANBAN-DONE T-03
