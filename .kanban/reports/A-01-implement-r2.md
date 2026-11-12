# A-01 implement r2

Commits on `kanban/A-01`: `d04d740` (provider), `c00b47e` (closed channel), `d5d63ab` (round 2).

## Deviation kept from r1: Cargo.toml

`rustls = { version = "=0.23.46", default-features = false, features = ["std", "aws_lc_rs"] }` as a direct
dependency. `Cargo.lock` gains one line (mssql-ui's dependency list), no new package. Reason (r1 report):
no direct dependency re-exports `rustls`, and no feature-flag-only setup avoids a panic (dropping ring
makes ureq panic on an ES connect before any default is installed; aws-lc-rs comes from tiberius).
Architecture review asks for a row in `.kanban/architecture.md`'s dependency table: outside my boundaries,
left to the overseer.

## Round 2 changes

| file | change |
|---|---|
| `src/ui/app/connection.rs` | `THREAD_STOPPED` const (`"the connection thread stopped"`), used by `thread_stopped`. New `channel_closed(profile_id)`: a link that never connected (`session.server` None) fails like a refused connect (reason in status line and under the profile row, link closed, held run dropped, session password kept); a connected link gets `thread_stopped` once (skipped when its session already says so) |
| `src/ui/app.rs` | `drain_events` calls `channel_closed` for a closed channel |
| `src/ui/app/tests/redis.rs` | dead Redis thread while connecting, run held: link gone, `pending` empty, tree shows the reason, Connect opens a new thread (Kv arm + headline case) |
| `src/ui/app/tests/connection.rs` | connected idle SQL link, handle dropped: session `Failed(THREAD_STOPPED)`, status line shows it |
| `src/ui/app/tests/tabs.rs` | dropped the redundant second `drain_events()` |

Review findings:
- test-coverage: Redis test added (medium); idle/connecting link asserted (medium); second drain dropped (low).
- test-coverage low (main.rs): the TLS test proves the installed provider stops the panic, not that `main`
  calls it; `main` cannot be unit-tested without opening a window. Kept as is, gap noted.
- architecture/code-guidelines per-frame re-run: now a one-shot guard.
- Red checks: the new Redis test fails on r1 behaviour ("the link stops connecting").

## Verification

`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green (lib 1045 passed, bin 2,
rest green/ignored).

Live (r1, unchanged worker code since): `live` 47, `live_redis` 17, `live_es` 7 passed. One-off probe
with main's provider: SQL `encrypt` on 14330 → `Connected`; ES `https://` against plain 19200 →
`ConnectFailed` (handshake on aws-lc-rs, no panic).

## Open

- `.kanban/architecture.md` dependency row for `rustls` (overseer).
- Live suites run with `encrypt` off and without main's install; TLS covered by the probe only. No local
  TLS Redis or https ES for a full handshake.
- Two test appends were written with a short bash heredoc instead of the edit tool.

KANBAN-DONE A-01
