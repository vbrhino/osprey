# Q-23 review — architecture (r2)

Re-review of r1 findings against `60bcb50..24f9ddf`. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (850 passed).

## r1 findings

| # | Finding | State |
|---|---|---|
| 1 | `decide_kv` duplicated `decide` | Fixed: `run_gate.rs` has one private `decide_with(script, classify, …)`; `decide`/`decide_kv` are one-line callers; `reason` shared. No new defect. |
| 2 | Ctrl+P not gated, vacuous test | Fixed: `show_search` returns early on `tab_is_kv()` (`app.rs:748`); test now runs two frames and a SQL counter-test proves the hint is drawn there. |
| 3 | `key_kinds` second owner, not cleared on close | **Not fixed.** Still a parallel map in `App` (`app.rs:161`, filled at `app.rs:579`); `close_link` (`connection.rs:195`) still does not clear it — only `Connected` does (`app.rs:488`). |
| 4 | `TreeAction::Kv` / `failed` param vs fixed interface | Overseer action (architecture.md update); nothing for the implementer. |
| 5 | Explain refused twice | Fixed: interception in `panels.rs` removed; `run.rs:186` remains. |
| 6 | Misrouted commands dropped silently | Fixed: `misrouted()` `debug_assert!`s on the wrong arm (`connection.rs:466`); `request_catalog` now skips Kv links so the assert is not tripped by normal flow. |

## Findings

- `src/ui/app/connection.rs:195` (`close_link`) — `self.key_kinds.remove(&profile_id)` missing, as asked in r1 #3. — Stale kinds of a closed connection survive until the next `Connected`. And `src/ui/app/tests/redis.rs:369-371` states "the kinds are cleared when a connection closes", which the code does not do, so the test comment documents behaviour that does not exist. Fix: one line in `close_link` next to `self.databases.remove(&profile_id)`, or correct the comment.

VERDICT: rework

KANBAN-DONE Q-23
