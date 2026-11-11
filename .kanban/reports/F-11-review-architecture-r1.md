# F-11 review — architecture, round 1

Checked: `git diff build...HEAD` (7 files), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green. No `Cargo.toml` or `lib.rs` change; only `ai/mod.rs` (+`pub mod plan`) and `ui/app.rs` (field, call, `mod plan_ai`) touched outside the card's files.

Note: `.kanban/architecture.md` lists no F-11 signatures, so there is nothing to diff the public items against. The one new public function (`ai::plan::plan_summary`) is what the card needs.

Threading: all UI-thread work (prompt build, window, send via the existing `send_ai` mpsc). Nothing blocks, DB thread untouched. Local-only is enforced twice: at preparation (`default_provider` → `allowed_providers`) and again at send (`permitted_provider`). The prompt window shows the exact text that is sent.

## Findings

- src/ui/app/ai.rs:131 — `plan_context` repeats the link lookup and `ContextInput` assembly of `ai_context` (ai.rs:170). Two places to keep in step if the context gains a field. Taste, not a defect; acceptable at this size.
- src/ui/app/plan_ai.rs:43 — `let Some(provider_id) = provider.id else { return }` returns silently. A stored provider always has an id, so it is unreachable in practice; no user impact.

No actionable defects in this facet.

VERDICT: accept

KANBAN-DONE F-11
