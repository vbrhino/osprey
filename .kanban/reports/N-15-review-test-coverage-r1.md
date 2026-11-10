# N-15 review — test-coverage (r1)

Scope: `git diff build...HEAD` (0a0fd56), `src/ui/session.rs`. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (session: 11 passed, 1 ignored).

## Coverage per criterion (mutation reasoning)

| Criterion | Test | Breakage it catches |
|---|---|---|
| `ContextChanged(key)` sets `context` | `context_follows_the_worker_until_the_connection_ends` (session.rs:491) | arm dropped / folded into the no-op arm; set-only-when-`None` (second change to `tempdb` asserted) |
| `Disconnected` clears `context` | same, last assert (session.rs:527) | `self.context = None` removed |
| `Connected` leaves `context` | same, assert after second `Connected` (session.rs:513) | `Connected` resetting `context` |
| `Explored` / `ExploreFailed` / `UseFailed` change nothing | `explorer_events_leave_the_session_unchanged` (session.rs:532) | any of the three touching server, context, query id, sets, row count, status or connect error — state set up non-trivially (connected, context set, running query with rows), checked after each event |

## Findings

None. Every criterion and its edge (replace, keep on reconnect, clear on disconnect) has a test that fails if the behaviour breaks; neither test restates the implementation or duplicates an existing one.

VERDICT: accept
KANBAN-DONE N-15
