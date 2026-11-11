# Q-13 review — code-guidelines, round 1

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean (751 passed, 5 ignored).

Findings:
- src/ui/app.rs:975-982 and src/ui/app/run.rs:324-326 — `match &self.link.backend` on a one-variant enum, written out at two call sites — when `Backend::Kv` arrives (Q-23) each site must be edited. A `Link::send(&self, Command)` and `Link::shutdown()` would keep the match in link.rs. Taste, not a defect: the card says the app reads the worker "only through `events()`/`cancel_flag()` or `link.backend`", so matching on `link.backend` is within scope.

No `#[allow]`, no dead code, no needless clones or allocations added. All moved fields are accessed through `app.link`. Diff is a pure move.

VERDICT: accept

KANBAN-DONE Q-13
