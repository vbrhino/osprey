# P-01 — implement r1

Commit `5172799` — "P-01: Pin serde_json, rfd, roxmltree; create the new module files" (branch-local, not pushed).

## Changed files

| File | Change |
| --- | --- |
| `Cargo.toml` | appended exactly the three lines of the brief to `[dependencies]`: `serde_json = "=1.0.154"`, `rfd = "=0.18.0"`, `roxmltree = "=0.21.2"` |
| `Cargo.lock` | resolved: `rfd 0.18.0`, `roxmltree 0.21.2`, `pollster 1.0.1`, `objc2-uniform-type-identifiers 0.3.2` (`serde_json 1.0.154` was already locked transitively, now a direct dep) |
| `src/lib.rs` | `pub mod ai;` |
| `src/model/mod.rs` | `pub mod export; pub mod plan;` |
| `src/store/mod.rs` | `pub mod ai; pub mod settings; pub mod tabs;` |
| `src/ui/mod.rs` | `pub mod ai_panel; cell_view; complete; palette; plan_view; run_gate; settings; tabs;` |
| `src/ai/mod.rs` (new) | `//!` line + `pub mod context; pub mod runner; pub mod tasks;` |
| new, one `//!` line each | `store/settings.rs`, `store/tabs.rs`, `store/ai.rs`, `model/export.rs`, `model/plan.rs`, `ai/context.rs`, `ai/tasks.rs`, `ai/runner.rs`, `ui/run_gate.rs`, `ui/cell_view.rs`, `ui/complete.rs`, `ui/palette.rs`, `ui/plan_view.rs`, `ui/tabs.rs`, `ui/ai_panel.rs`, `ui/settings.rs` |

No logic, no public items, no tests added — the card is scaffolding only. Declarations are alphabetical, matching the existing `mod.rs` style; the set of modules per file equals the module tree in `.kanban/architecture.md` (lib 7, model 4, store 8, ui 16, ai 3).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green (`~/.cargo/bin/cargo`, cargo 1.99.1):

- `cargo fmt` — no changes needed after writing the files.
- `cargo clippy --all-targets -- -D warnings` — `Finished dev profile`, no warnings.
- `cargo test -q` — unit: 247 passed, 0 failed, 3 ignored; `tests/live.rs`: 22 ignored; examples: 2 passed; doc-tests: 0. Exit 0.
- `cargo build` also green (acceptance criterion 1).

No connection to port 1433 was made.

## Open / notes for review

- The brief's **Standards** bullet "No new dependency; do not edit `Cargo.toml`" contradicts its own **Constraints** and the card scope, which require appending the three pinned lines. Followed the card-specific instruction (Constraints + acceptance criterion 2); the Standards bullet reads as board boilerplate.
- The three crates are declared but unused until their cards (P-11 export/serde_json, P-19 roxmltree, P-12/P-13 rfd). No `unused_crate_dependencies` lint is enabled, so clippy stays clean.
- Nothing else left open.

KANBAN-DONE P-01
