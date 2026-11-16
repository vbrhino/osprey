# Y-33 review — architecture, round 2

Checked the r1 findings against `HEAD` (e0f581e). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` green (1790 passed).

1. Redirects — fixed: `.max_redirects(0)` on the broker agent (worker.rs:150); a 3xx reports as a status.
2. Lifetime expression — fixed: token.rs:87 uses `UNKNOWN_LIFETIME.as_secs()`.
3. `App::spawners` — fixed: dropped; `Spawners` built inline at its call sites.
4. ES coupling — fixed: shared helpers moved to `engine/http.rs` and `model/json.rs`; no `es::` import left in `src/pulsar/`.
5. Unreachable non-GET branch — fixed: removed; `request` doc states the gate refuses non-GET before a socket and `send_once` builds only a GET.
6. architecture.md — fixed: pulsar files, signatures, `engine/http.rs` and the v10 columns listed.

No new defect from the fixes.

VERDICT: accept
KANBAN-DONE Y-33
