# P-35 review — test-coverage (r1)

Checks:
- `cargo test -q`: 512 passed, 4 ignored (lib); all green.
- `cargo test -- --list` at `build` vs HEAD: 561 entries each, `diff` empty → same tests by name and count (AC 3).
- Diff touches only `src/ui/app/tests/mod.rs` (imports) among test files; no test bodies changed.
- `src/ui/app.rs` is 231 lines (< ~400); four child files hold the moved code (AC 1, 2 are structural; the compiler plus the 561 unchanged tests guard them).

Findings: none. Pure move card, out of scope: new tests and behaviour change. Existing tests (connection/panels/run/gate) already exercise the moved methods through `super::*` and the new `use` lines; a dropped or altered method would fail to compile or fail those tests.

VERDICT: accept
KANBAN-DONE P-35
