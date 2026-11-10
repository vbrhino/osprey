# P-29 — Settings: AI providers

You implement card P-29 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-29-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/settings.rs` as in `.kanban/architecture.md`.

## Constraints
- Do not invent CLI flags beyond the three examples given.

## Boundaries
Only `src/ui/settings.rs`.

## Acceptance criteria
- [ ] `split_command` splits on whitespace, honours `'…'` and `"…"` and backslash escapes; unclosed quote → `Err`; empty → `Err`
- [ ] the window lists providers (name, command, `local`, default ★); a form with name, one `Command` line, `Local model` checkbox, `Default` checkbox; Save → `Save`, Delete (with confirm) → `Delete`
- [ ] examples shown under the command field: `claude -p`, `qwen`, `ollama run qwen3`; a note: the prompt contains schema, SQL and (when you include them) result rows, so run AI CLIs without tool or file permissions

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

### test-coverage
# P-29 review — test-coverage, round 1

fmt, clippy, tests: green (378 passed).

## Findings

1. src/ui/settings.rs (`the_form_shows_the_examples_and_the_warning`) — `EXAMPLES[0]` ("claude -p") is also the `hint_text` of the empty Command field, drawn as a text shape. The assertion passes even if the "Examples:" row is removed or loses `claude -p`. Only `qwen` and `ollama run qwen3` are really guarded. Fix: give the command a value before reading the texts, or count occurrences, so the hint no longer matches.

2. src/ui/settings.rs (`split_command` tests) — no test for the trailing-backslash `Err` ("A command may not end in a backslash."). That is an unclosed-escape branch of the criterion (backslash escapes); dropping it silently swallows the backslash.

3. src/ui/settings.rs (`split_command` tests) — no test for the truly empty string `""` (only `"   "`). Criterion says "empty → Err"; a regression to e.g. `line.is_empty()` check ordering would pass. Add `split_command("")`.

4. src/ui/settings.rs (`split_command` tests) — no test for `started` semantics: an empty quoted argument (`claude -p ""` → `["-p", ""]`) and adjacent quote/bare concatenation (`a"b c"d` → one word). Replacing `started = true` on quotes with a non-empty-word check would pass all current tests but drop empty args.

5. src/ui/settings.rs (`an_argument_with_a_space_survives_the_form_round_trip`) — only a space is round-tripped. The `quoted` branches for `"`, `'` and `\` are untested; dropping the `\\` escaping in `quoted` would corrupt such args on the next Save with no failing test. Add args like `say "hi"`, `C:\x`, `it's`.

6. src/ui/settings.rs — Cancel is untested: it must close the form and emit no action (neither Save nor Delete). Also untested: Delete is disabled while the open form is a New (id `None`), and the Delete confirmation does not fire when the form was never saved.

7. src/ui/settings.rs (`a_frame_without_a_press_asks_for_nothing`) — weak: catches only an every-frame action. Largely redundant with the `None` asserts in other tests. Low value; keep or drop.

8. src/ui/settings.rs — Local/Default checkboxes are never clicked; tests set `form.provider.local` directly. Criterion "a form with … checkboxes" and the Save carrying their state are covered only by field assignment. A checkbox bound to the wrong field would pass. Exercise via `press(…, "Local model")` / `"Default"` then Save.

## Verdict

Criteria 1 and 2 are mostly covered; criterion 3 note/example is partly vacuous (finding 1). Gaps are in edge cases, not core behaviour.




