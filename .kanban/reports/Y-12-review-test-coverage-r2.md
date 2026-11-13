# Y-12 review: test-coverage (round 2)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -D warnings` and `cargo test -q` all pass. 1568 tests passed; 1 transfer test is ignored, the live-SQL connect test.

## Round-1 findings

1. Fixed: `src/store/transfer.rs:716-733`. The test imports twice into a store that holds `orders` and asserts `orders (2)` then `orders (3)`, so a numbering that starts at 3 now fails.
2. Fixed: `src/ui/app/tests/transfer.rs:226-255`. After a wrong unseal, the test asserts that `choices()` is empty and that Import leaves `store.profiles()` unchanged. A preview after `Err` would make it fail.
3. Fixed: `src/ui/app/tests/transfer.rs:279-310`. Erase now goes through the app: replacing a profile whose host moved clears the stored password. The test also covers the new session-password override.
4. Fixed: `src/ui/app/tests/transfer.rs:385-393`. The vault write now runs in CI. A profile saved first makes the id differ from the file index, so a write under the index or the old id fails. Only the connect step stays live-only.
5. Fixed: `src/store/transfer.rs:736-741` now tests `default_for`.
6. Fixed: `src/store/transfer.rs:743-763`. A trigger refuses the second insert, and the test asserts that nothing was saved. A commit per profile would fail it.
7. Fixed: `src/ui/app/tests/transfer.rs:178-222`. A locked-vault export asks for the unlock, writes nothing before it, and carries the vault password after it.

## New defects from the fixes

None. One branch is new and untested: `src/store/transfer.rs:323` (`_ if profile.auth == Auth::None => Erase`). It can only be reached for Auth::None profiles, whose stored password no connection uses, so its impact is low. It does not block.

VERDICT: accept
KANBAN-DONE Y-12
