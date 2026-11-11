# S-05 review — architecture, r1

Checked: `git diff build...HEAD`, `.kanban/architecture.md` (Server health, lines 1167-1225). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are green (980 passed).

Findings:

- `src/ui/session.rs:108` — extra `Event::Health(_) | Event::HealthFailed(_)` arm, outside the card's file list. The `apply` match is exhaustive, so it has to be there to compile. App returns early, so the arm is dead at runtime. The card's "one ignore arm in app.rs" only works with this arm, so no action; S-10 should keep the early return in app.rs and not rely on this arm.

No other findings:

- Public signatures match `architecture.md` (`Level`, `HealthItem`, `Health`, `worst`, `bytes`, `show_health`, the two `Event` variants).
- Nothing was added beyond the listed files except the unavoidable `pub mod` lines in `engine/mod.rs` and `ui/mod.rs`.
- No extra traits, generics or abstractions. Threading is untouched.

VERDICT: accept

KANBAN-DONE S-05
