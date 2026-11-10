# Review N-03 — architecture, round 1

Scope checked: `git diff build...HEAD` touches only `src/conn/config.rs` (card file) and `src/ui/connect.rs` (two `read_only: false` compile fixes, as the card allows). No `Cargo.toml`, `lib.rs` or `mod.rs` changes. Other literals (`src/db/worker.rs:331`, `tests/live.rs:30`) use `..ConnConfig::default()` and need no edit.

Signatures against `.kanban/architecture.md`:
- `ConnConfig` gains `pub read_only: bool`, field order as listed; `Debug` hand-written, `derive(Debug)` removed.
- `DbKey { server_name, database }` with exactly `Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord` and the specified doc line.
- `to_tiberius` / `display_name` untouched; existing tests green.
- No new traits, generics or abstractions. No threading code touched.

`cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test -q`: clean (90 passed, 8 ignored).

Findings: none.

Note (not a finding for this card): `#[derive(Default)]` yields `read_only: false`, while architecture.md says a new *profile* defaults to read-only on. That default belongs to the profile layer (N-11/N-17), not `ConnConfig`; those cards must set it explicitly.

VERDICT: accept
KANBAN-DONE N-03
