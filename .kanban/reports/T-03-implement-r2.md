# T-03 report (round 2)

## Changed
- `examples/uat_report.rs`: single test split into four (rerun replaces, failed ends on last shot, several scenarios incl. passed / no-result / summary count, dark+offline+escaped).
- `tests/uat/support.rs`: first log line of a run empties `steps.jsonl` (removed scenarios no longer linger); test that screenshot paths are logged relative.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green; `cargo test --example uat_report`: 4 passed.

## Open
- Writer/reader JSON-key round-trip and `Drop` pass/fail are not unit-tested (writer lives in the uat test crate, reader in an example); covered by the live run only.
- A single-scenario run empties the log, so the report then lists only that scenario.

KANBAN-DONE T-03
