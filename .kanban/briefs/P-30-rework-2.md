# P-30 — AI panel: ask, explain, optimize, format, fix

You implement card P-30 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-30-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/ai_panel.rs` as in `.kanban/architecture.md`.

## Constraints
- `apply` and the action mapping are tested; drawing is exempt.

## Boundaries
Only `src/ui/ai_panel.rs`.

## Acceptance criteria
- [ ] a provider combo (default preselected; providers the profile may not use are not listed — the app passes the allowed ones), a multi-line input, buttons `Ask` (Ctrl+Enter in the input), `Explain`, `Optimize`, `Format`, `Fix error` (enabled only with an error), `include results` checkbox (off by default, reset after each request), `Cancel` while running
- [ ] the answer streams in as text; each SQL block (from `sql_blocks` on the text so far) renders as a code box with `Insert`, `Replace`, `Run` buttons
- [ ] `apply` appends only chunks of the current request; `Done`/`Failed` end it (failure shown in red)
- [ ] no providers: the panel says `Configure an AI command in Settings`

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
# P-30 review — architecture, round 1

Scope: `git diff build...HEAD` touches only `src/ui/ai_panel.rs`. Signatures match architecture.md (`running` field replaced by `request_id.is_some()`, fine). No threading, channel or other-module impact. fmt/clippy/tests green.

## Findings

- src/ui/ai_panel.rs:~157 (`presses.ask = ….clicked() || asked_by_key`) — Ctrl+Enter bypasses `usable.ask`: while a request runs (or with blank question), the key still yields `presses.ask`, and `action()` returns `Request` for a non-blank question. Panel then emits a second Request while one runs — the exact case `running_leaves_only_cancel_usable` says must be impossible; `started()` of the second silently replaces the followed id. Fix: `asked_by_key && usable.ask` (still consume the shortcut). Add a test: Ctrl+Enter in focused box with `request_id` set returns None.
- src/ui/ai_panel.rs `Usable`/`Presses` — two identical 6-bool structs; one `[bool; N]` or reuse of `Presses` for both would do. Taste only, not a defect.





### code-guidelines
# P-30 review — code-guidelines r1

fmt, clippy `-D warnings`: clean.

- src/ui/ai_panel.rs `show_controls` (`asked_by_key = focused && consume_shortcut`) — Ctrl+Enter is not gated by `usable.ask`; only the button click is. While a request runs (box keeps focus, `usable.ask == false`) Ctrl+Enter yields `presses.ask` → `AiAction::Request`, a second command while the panel follows the first id (the very scenario `running_leaves_only_cancel_usable` guards against; AC: only Cancel while running). Fix: `asked_by_key = usable.ask && focused && ...` (compute `usable` first), add a test with a running panel + Ctrl+Enter.
- src/ui/ai_panel.rs `show_answer` — `let mut action = None; ... return action;` returns a known `None`; write `return None` / init `action` after the early return.
- src/ui/ai_panel.rs `show_answer` — `sql_blocks(&self.answer)` re-parses and allocates a `Vec<String>` every frame while streaming, then `show_block` clones again on click. Acceptable for UI sizes; note only (no change required).
- src/ui/ai_panel.rs test `a_blank_question_or_a_missing_provider_usables_no_task` — name is garbled ("usables"); rename e.g. `a_blank_question_or_a_missing_provider_allows_no_task`.
- src/ui/ai_panel.rs `Presses` / `Usable` — six parallel bool fields each, the button row repeats the same `add_enabled(...).clicked()` six times; table-driven (array of (label, enabled)) would shrink it. Taste, not a defect.





### test-coverage
# P-30 review — test-coverage (r1)

Ran `cargo test -q`: 403 passed. Findings below.

1. src/ui/ai_panel.rs:184-185 — `presses.ask = clicked() || asked_by_key` bypasses `usable.ask`. Ctrl+Enter while a request runs (Ask button disabled) still yields `AiAction::Request`, so a second command starts. No test covers Ctrl+Enter with `request_id` set. `ctrl_enter_asks_only_while_the_question_box_has_focus` only covers focused vs unfocused on an idle panel. Add a frame test with `asking()` plus Ctrl+Enter that expects `None`. This is a probable defect, not only a gap. Same for a blank input with Ctrl+Enter (the `pressed_task` guard covers it, but nothing at frame level asserts it).
2. src/ui/ai_panel.rs:322-343 — the AC "each SQL block renders as a code box with `Insert`, `Replace`, `Run`" has no test. Nothing checks that a click yields `Insert(block)`, `Replace(block)` or `Run(block)` with the right text. Swapped variants, or every button emitting the same action, would pass. Nothing checks that one block appears per `sql_blocks` entry (two blocks, click the second's Run → its SQL). `show_block` is a `show*` fn, but this mapping is the card's core behaviour. A frame test with a pointer click on a button's rect (found via the shapes or a response id) would catch it.
3. src/ui/ai_panel.rs:224-245 — no test that the streamed answer text appears or that blocks are derived from the text so far (a half-open fence mid-stream, then closed). The AC "SQL block from `sql_blocks` on the text so far" is untested at panel level. Failure "shown in red" is also untested (`error_fg_color` label present after `Failed`, gone after `started`).
4. src/ui/ai_panel.rs:208-221 — the provider combo is untested: that only the passed providers are listed, and that a choice in the combo reaches `provider_id` of the request. `a_request_carries_the_row_flag_and_the_selected_provider` calls `action()` directly with a hand-fed provider id and never goes through `self.provider`. A combo wired to the wrong field passes.
5. src/ui/ai_panel.rs:220 — the `include results` checkbox is not tested end to end. The default off is only implied by `include_rows: false` in the Ctrl+Enter test. Nothing checks that ticking it reaches the request (only `action()` is fed `true` by hand), nor that it resets after a request. `started` resets it, but no test goes through the app flow (tick, request, `started`, untick).
6. src/ui/ai_panel.rs:536-584 `each_button_asks_for_its_own_task` — each case has a single press. Priority among simultaneous presses (explain+format, etc.) is untested. Low value, so optional.
7. src/ui/ai_panel.rs:145-156 `select_provider` — the `id: None` provider case is untested (the combo would show `no provider` while `usable` blocks everything). Minor.
8. src/ui/ai_panel.rs:496-500 `fix_error_is_usable_only_with_an_error` — OK on its own. The `has_error` flag is never passed `true` through `show` (`frame` hardcodes `false`), so the wiring of `has_error` into `usable` is untested. A swapped argument order in `usable(...)` (the `has_error`/`running` bools) would pass every test except through `show`. Add a `frame` parameter for `has_error`.

Tests that catch no plausible bug: none clearly redundant. `a_blank_question_or_a_missing_provider_usables_no_task` and `running_leaves_only_cancel_usable` overlap slightly but assert different branches.




