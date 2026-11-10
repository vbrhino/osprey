# P-31 — App: AI panel, settings, data boundary

You implement card P-31 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-31-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Wire the AI modules into `src/ui/app.rs` as in `.kanban/architecture.md` (section AI).

## Constraints
- Test on test channels: hold the `AiHandle` channels like the worker's.

## Boundaries
Only `src/ui/app.rs`.

## Acceptance criteria
- [ ] the right side panel has two tabs: `History`, `AI`; a `Settings` button in the connection bar opens the settings window
- [ ] a request builds `ContextInput` from the active tab (SQL, selection, last error, its first result set, the catalog of the current database), `build`s, `prompt`s and sends `AiCommand::Run`
- [ ] a profile with `ai_local_only` lists only `local` providers; a request with a non-local provider on such a profile is refused before anything runs (tested)
- [ ] `include results` is passed through; without it the context holds no rows (tested by inspecting the prompt sent on the test channel)
- [ ] `Insert` inserts at the cursor, `Replace` replaces the editor text, `Run` replaces and runs through the normal gate
- [ ] the AI thread is shut down on exit

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# P-31 review — architecture (r1)

Scope checked: `git diff build...HEAD` (src/ui/app.rs, new private submodule src/ui/app/ai.rs, app/view.rs, app tests).
No `Cargo.toml`, `lib.rs`, `mod.rs` or other-module changes. Public signatures of `ui/app.rs` unchanged; AI thread via
`ai::runner::spawn`, `std::sync::mpsc` only, UI drains `try_recv()` per frame, `Shutdown` sent in `on_exit`.
The `app/ai.rs` submodule follows the existing `app/{connection,run,view,…}.rs` split; not a finding.
`cargo fmt --check`, `clippy -D warnings`, `cargo test`: green (604 passed).

## Findings

- `src/ui/app/ai.rs:112` and `src/ui/app/ai.rs:132` — the last error comes from `self.session.status`, not from the
  active tab's `Tab::status` (`src/ui/tabs.rs:35`, which `app.rs:465` sets per tab). — The tab owns its query outcome;
  the session status is the last query of *any* tab. Fail on tab A, switch to tab B, ask AI: the prompt pairs B's SQL
  with A's error and `Fix error` is enabled on B. Breaks AC "builds `ContextInput` from the active tab (… last error …)".
  The test `tests/ai.rs:213` seeds `session.status` directly, so it cannot catch this; it should set the tab's status
  and assert another tab's failure does not leak.
- `src/ui/app/ai.rs:112-115` re-implements `last_error()` (same file, :131) inline; `src/ui/app/ai.rs:28-31` and
  `:60-63` compute `local_only` twice. — Two copies of the rule that gates what reaches a provider can drift; one
  helper each (`fn ai_local_only(&self) -> bool`, call `last_error()`) keeps the enforcement and the listing on one source.




### test-coverage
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



