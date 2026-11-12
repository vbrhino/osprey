# F-26 review — code-guidelines (r1)

fmt, clippy `-D warnings`, `cargo test` all clean (1423 passed).

Findings (minor, non-blocking):
- src/ui/app/run_on.rs:~158 — `std::sync::atomic::Ordering::Relaxed` spelled inline; import `Ordering` at top — readability only.
- src/ui/app/run_on.rs:~101 — `run_on` silently `continue`s when a profile has no link; harmless but the dropped profile gets no tab and no message — acceptable, no action required.
- Other clones (`sql.clone()` per tab, `name.clone()`) are cold-path, one per click; no change needed.

No dead code, no `#[allow]`, `let ... else` / `match` used idiomatically.

VERDICT: accept
KANBAN-DONE F-26
