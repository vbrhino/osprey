# A-08 review — architecture, round 2

Checks: fmt, clippy -D warnings, tests green (1314 passed).

Round-1 findings
- Dialog database: fixed — `gate_for` returns `(Gate, judged database)`, passed through `ask` to `ConfirmDialog`; tests added in gate.rs.
- Case rules: fixed — `confirm_writes_on` delegates to `confirm_writes_of` (map, then store, then env default; all case-insensitive).
- New `script_pieces.rs` / architecture.md drift: noted in r1 as informational; unchanged, not a defect. Update architecture.md at merge.
- Store-error swallow in `confirm_writes_of`: accepted in r1; unchanged.

New defects from the fix: none. `ask` taking a `(kind, reason, database)` tuple is slightly awkward but not wrong.

VERDICT: accept

KANBAN-DONE A-08
