# P-27 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ai/runner.rs`; no `Cargo.toml`, `mod.rs` or other module change. Public items (`AiCommand`, `AiEvent` with `#[derive(Debug)]`, `AiHandle` with `std::sync::mpsc` channels, `spawn(notify: impl Fn() + Send + 'static) -> AiHandle`) match `.kanban/architecture.md:651-660` exactly. Program spawned via `Command::new` + `.args` (no shell). No `Arc<Mutex>`, no traits/generics beyond the spec; `spawn_with_idle_timeout` is a private test seam. Per-request stdin/stdout/stderr helper threads are the minimum std needs for non-blocking pipes; the AI thread itself never blocks on a pipe. `cargo fmt --check`, `clippy -D warnings`, `cargo test` green (7 runner tests).

## Findings

- src/ai/runner.rs:200 — `kill()` signals only the direct child. A provider that is a wrapper (`sh -c …`, a shell script around `claude`) leaves grandchildren running; they keep the stdout/stderr pipes open, so the reader threads stay blocked until the grandchild exits. Request events stay correct (receiver is dropped, `finish` drain is bounded by `EXIT_DRAIN`), but a cancelled/timed-out wrapped command keeps running and costing. A proper fix (process group + group kill) needs `libc`/`nix`, i.e. a `Cargo.toml` change outside this card — record as a follow-up, not rework.
- src/ai/runner.rs:171-173 — stderr lines reset `last_output`, so a command that only writes progress to stderr never hits the 300 s timeout. AC says "no output"; acceptable reading, but worth one doc line on `IDLE_TIMEOUT` stating stderr counts.

VERDICT: accept
KANBAN-DONE P-27
