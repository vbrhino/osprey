# F-11 implement r1

## Changed
- `src/ai/plan.rs` (new, `pub mod plan` in `src/ai/mod.rs`): `plan_summary(&Plan) -> String`. Masks string/number literals in the statement (untokenizable statement hidden), lists warnings, skew, missing indexes, costliest operators; hard budget 4000 chars; actual-row text only when the plan has actual rows. Tests inline.
- `src/ui/app/plan_ai.rs` (new): "Explain with AI" prompt window (text shown read-only, provider + local/remote, Send/Cancel), `explain_plan_with_ai`, `send_plan_prompt`.
- `src/ui/app/ai.rs`: `ask_ai` split into `permitted_provider` (local-only rule) + `start_ai_request`; added `default_provider`, `plan_context` (db/env/read-only only; no editor SQL, error or rows).
- `src/ui/app/view.rs`: button under each plan; `src/ui/app.rs`: `plan_prompt` field, module, window call.
- `src/ui/app/tests/ai.rs`: 5 tests (local-only picks local; local-only without local sends nothing; Send rechecks the rule; prompt shown before send and sent as shown, no editor SQL or literals; button opens prompt).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — all green.

## Open
- One public item beyond architecture.md: `ai::plan::plan_summary` (no signature existed for the summary). Plan prompt goes through `Task::Ask`, so `Task` is unchanged.
- Plan prompt uses the default allowed provider (no picker in the window).

KANBAN-DONE F-11
