# F-11 review: code-guidelines (r1)

Ran `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean.

Findings (non-blocking, taste):
- src/ui/app/ai.rs:~118 — `.map(|provider| (*provider).clone())` on `&&AiProvider`; `.copied().cloned()` states it better. Cosmetic.
- src/ui/app/view.rs:~520 — `plan.clone()` per click clones the whole `Plan` to dodge the `&mut self` borrow. Runs once per click only; acceptable.
- src/ai/plan.rs:~101 — `operator_line` is built (allocated) for every operator before ranking, though at most 30 are shown. Plans are small; not a hot path.

No dead code, no `#[allow]`, no needless clones on hot paths, `match`/`let-else` used idiomatically.

VERDICT: accept

KANBAN-DONE F-11
