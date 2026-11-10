# P-31 review — code-guidelines, round 1

fmt, clippy `-D warnings` and tests (604) pass. No `#[allow]` added.

Findings (taste-level, none a defect):

- src/ui/app.rs:591-593 (`chars_between`) — allocates a `String` every frame while text is selected, though the selection is only read on an AI request — hot path. Keep the `(from, to)` char range in `editor_selection` and slice `&buffer[byte_at(..)..byte_at(..)]` inside `ai_context`.
- src/ui/app/ai.rs:298-301 and 331-334 — the `connected.is_some_and(|p| p.ai_local_only)` expression is written twice; the rule that guards the privacy line should have one source. Extract `fn local_only(&self) -> bool`.
- src/ui/app/ai.rs:382-385 vs 401-405 — `Status::Failed(message) => Some(..)` match is duplicated in `ai_context` and `last_error`. The split borrow of `tabs` forces it; a free fn `failure(&Status) -> Option<&str>` used by both removes the copy.
- src/ui/app.rs:246-249 — `ai_providers.clone()` into `Settings::new` keeps two copies of the list in sync by hand (`reload_ai_providers` clones again). Acceptable now; note if Settings can borrow instead.

VERDICT: accept

KANBAN-DONE P-31
