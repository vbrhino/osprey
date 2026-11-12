# A-08 implement r2

Answers the round-1 reviews (architecture: rework, test-coverage: rework, code-guidelines: accept).

## Changed
- `src/ui/app/run.rs`: `gate_for` returns the gate plus the database it judged; the confirm dialog names that database (`USE other; DELETE` names `other`, not the starting database). `confirm_writes_on` delegates to `confirm_writes_of`: one case rule, one stored-else-default path for bar and gate. `gate_for`'s fallback is lazy.
- `src/store/settings.rs`: private `setting` inlined into `confirm_writes`.
- `src/ui/app/script_pieces.rs`: tests no longer leak; new tests for quoted/doubled-quote/lowercase targets, `USE x;` and bare `USE`, untokenisable script.
- `src/ui/app/tests/gate.rs`: new tests — unvisited Production database asks and dialog names it; mixed scripts (first Confirm wins, SELECT after `USE on_db` does not ask); cached setting wins over store in any case; actual plan after `USE`; two Production profiles with one server name each store their default.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green.

## Open
- `confirm_writes_of` swallows a store read error into the environment default (no `settings_error`); `load_confirm_writes` reports it. Left as is (reviewer: acceptable).
- Existing per-server settings are dropped by migration 5 (Acceptance/Production re-default to on, others off).
- `architecture.md` (outside boundary) still shows `confirm_writes(&DbKey)` and the old `db_settings` columns; update at merge.
- History and favourites stay server-keyed.

KANBAN-DONE A-08
