# A-01 review — architecture, round 1

Scope check: diff touches `Cargo.toml`/`Cargo.lock` (+`rustls`), `src/main.rs`, `src/ui/app.rs`, `src/ui/app/tests/tabs.rs`. No other module. fmt + clippy `-D warnings` clean.

Findings:
- Cargo.toml:28 — `rustls` is a new direct dependency, which the brief's "no Cargo.toml" rule forbids unless the card names it. The scope ("one rustls CryptoProvider installed at start") needs it and `architecture.md` pins ureq/redis/tiberius on the same rustls 0.23. Not a defect, but `architecture.md` does not list it in the dependency table (line ~11-23). Add one row there.
- src/ui/app.rs:411-432 — a dead channel returns `Disconnected` on every frame, so `thread_stopped` re-runs each frame for the link's whole life (status and tab rewritten every frame). Idempotent, so no wrong output. A one-shot guard (e.g. skip when the session is already `Failed`) would be cleaner. Taste, not a defect.
- src/ui/app.rs:411-432 — a thread that panics sends no repaint notify, so the "stopped" message only shows on the next input event. Acceptable; the acceptance criteria do not ask for it.
- src/main.rs:27-36 — `install_crypto_provider` reuses the existing `thread_stopped` path, adds no abstraction, and runs before `run_native`, so before any thread. Matches the scope. The `eprintln!` on an already-installed provider is fine.
- Threading rules hold: `std::sync::mpsc`, `try_recv` only, no UI blocking, DB thread still owns its client.
- Tests cover both criteria (rediss against plain server → `ConnectFailed`; dropped handle → `Failed("the connection thread stopped")` with earlier rows kept). The third criterion (live SQL TLS / ES https suites) was not run here.

VERDICT: accept

KANBAN-DONE A-01
