# N-03 review — test-coverage, round 1

Checked: `git diff build...HEAD` (src/conn/config.rs, src/ui/connect.rs). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (92 passed, 8 ignored).

AC coverage:
- Redaction, non-empty → `"***"`: exact-string test `src/conn/config.rs:169`; also fails if `"pw"` leaks.
- Redaction, empty → `""`: `src/conn/config.rs:182`.
- Every other field shown, incl. `read_only`: exact-string test pins names, order, presence.
- `DbKey`: matches `architecture.md:201-203` verbatim; derive-only, a test would assert trivia — none needed.
- `to_tiberius` / `display_name` unchanged: existing tests untouched and green.

Findings:
- `src/conn/config.rs:171` (with fixture `:95-96`) — `trust_cert`, `encrypt`, `read_only` all `true` in the exact-string test, so a copy-paste bug like `.field("read_only", &self.encrypt)` (or a trust_cert/encrypt swap) still passes. Minor: the test proves the fields are printed, not that each one shows its own value. Fix: in this test give the three bools different values (e.g. `encrypt: false, read_only: true`). Not blocking.

VERDICT: accept

KANBAN-DONE N-03
