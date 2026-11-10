# P-31 review — test-coverage (r1)

`cargo test -q`: 604 passed, 0 failed.

## Findings

- `src/ui/app/ai.rs:73` + `src/ui/app/tests/ai.rs:127` — the enforcement is only tested in one direction (local-only profile, non-local provider → refused). Every allowed request uses a local provider on a profile with `ai_local_only: false`. Two plausible bugs pass the whole suite: `if !provider.local` (drops the profile check: a non-local provider is refused on every profile) and `if local_only` (a local-only profile refuses its local provider too). Needed: a local-only profile with the local provider sends `AiCommand::Run`; a normal profile with the non-local provider sends `AiCommand::Run`.
- `src/ui/app/ai.rs:182` + `src/ui/app/tests/ai.rs:105` — `allowed_providers` is only tested with `local_only = true`. A filter of `provider.local` alone (ignores the profile) hides every cloud provider on every profile and passes. Needed: a profile without `ai_local_only` lists both `here` and `cloud`.
- `src/ui/app/ai.rs:50` — AC "`Replace` replaces the editor text" has no test. Swapping it for `insert_at_cursor`, or dropping it, goes unnoticed. Needed: `AiAction::Replace` on a non-empty buffer leaves exactly the new SQL.
- `src/ui/app.rs:877` (`chars_between`) and `src/ui/app.rs:856` (`editor_caret` range) — the selection that reaches the prompt is never derived in a test: `the_selection_and_the_last_error_travel_with_the_request` sets `app.editor_selection` directly (tests/ai.rs:210). A byte/char mix-up in `chars_between` (e.g. slicing `buffer[from..to]`) or a swapped/unordered range passes. `chars_between` is a pure helper; test it with a non-ASCII buffer (`"SELECT 'é' FROM t"`), and with a reversed (primary > secondary) selection through `editor_caret` or one frame of the editor.
- `src/ui/app/ai.rs:122` — AC says the context holds the tab's *first* result set; `without_include_results_the_prompt_holds_no_rows` pushes a single set, so `tab.sets.last()` passes. Needed: two sets with distinct values; the prompt holds the first, not the second.
- `src/ui/app/ai.rs:68` (`PROVIDER_GONE`) and `src/ui/app/ai.rs:94` (`AI_THREAD_STOPPED`) — both refusal paths are untested. A request for a deleted provider id, or a request on a dead AI channel (`ai_without_a_thread()` already gives one), would otherwise fail silently or keep the panel following a request that never answers. Low cost: the fixtures exist.

## Not findings
- Insert at cursor, Run through the gate, include results on/off, buffer+catalog in prompt, stale request ids, side tabs, settings button, save→panel reload, shutdown on exit: each has a test that fails if the behaviour breaks.

VERDICT: rework
KANBAN-DONE P-31
