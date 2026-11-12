# U-05 — Typing in a 50 000-line script stays under 16 ms

You implement card U-05 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/U-05-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The perf suite of 2026-11-12 measured `editor_type_50k` at p95 79 ms per keystroke (budget 16), after syntax highlighting (F-18) landed.

Measure with `PERF_ONLY=editor_type_50k cargo run --release --example perf_frames` before and after; put both in the report.

## Working rules
- Commit after every step that compiles.
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`.

## Boundaries
`src/ui/editor.rs`, the highlighter module F-18 added, `examples/perf_frames.rs`.

## Acceptance criteria
- [ ] `editor_type_50k` in `examples/perf_frames.rs` p95 ≤ 16 ms (today 79 ms)
- [ ] `editor_type_5k` and `editor_scroll_50k` stay within budget
- [ ] highlighting stays correct after an edit that opens or closes a block comment (test)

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
# U-05 review — test-coverage (r1)

Scope: `git diff build...HEAD`. Only one test added (`typing_a_block_comment_open_or_closed_recolours_the_lines_below`); `cargo test -q` passes.

Findings:

- src/ui/editor.rs:1173 (`sql_respan`) — no equivalence test against `sql_spans`. The incremental lexer is new, has shift/sync/straddle logic, and the only guard is one scenario (typing `/*` then `*/` as a single chunk, 300 identical lines). Bugs it would miss: wrong `delta` shift after a newline insert/delete, a multi-line string literal (`'...\n...'`) opened/closed by a quote, `--` line comment edits, edit at byte 0 / at end of text, deleting (not inserting) text, multi-byte chars (`é`) before the edit. Add a table/property test: for a set of (old, new) pairs, `sql_respan(new, sql_spans(old), Edit::between(old, new)).0 == sql_spans(new)`.
- src/ui/editor.rs:~791 (`Edit::between`) — no unit test. Front/back overlap (`room` cap), char-boundary back-off of `start` (multi-byte char changed), identical texts, pure insert, pure delete, repeated chars (`aaa` -> `aaaa`) are all untested; an off-by-one gives a wrong `new_end`/`delta` that silently corrupts spans or paragraph reuse. Pure helper, so not exempt.
- src/ui/editor.rs:824 (`lay_out` paragraph reuse) — nothing asserts the reuse the card is about: that untouched paragraphs keep their `Arc` galley (`Arc::ptr_eq`) and that only the touched line(s) are laid out again. A regression to a full re-layout passes every test (the only guard is the perf example, which is not a test). Also untested: reused paragraphs after a line insert/delete (the `old_next` / `start - delta` matching), wrapped lines (finite `wrap_width`), trailing `\n`, empty text (`paragraphs.is_empty()` branch), non-Mssql kind (full re-highlight path), wrap_width change with same text.
- src/ui/editor.rs:2745 — the new test types `/*` and `*/` as one chunk each; a single `/` then `*` keystroke (the real typing case, and the `straddled` check where an old run reaches into the edit) is not exercised. It also only checks colours of `foo` and `2`, not the lines above the edit or that the galley text still equals the buffer. Add one-char-at-a-time typing and a check that lines above stay unchanged.
- src/ui/editor.rs:2705 (`color_of`) — rewritten to read glyph mesh colours with manual `chars` accounting against `ends_with_newline`; no test of the helper itself, and the concat galley's single plain section means the old section-based lookup can no longer be used, so a wrong index silently returns `None`/wrong colour. Existing tests that call it pass, which gives some coverage, but a wrapped-line or multi-byte case is untested.
- AC1/AC2 (`editor_type_50k` p95 ≤ 16 ms, `editor_type_5k`, `editor_scroll_50k`) — only in `examples/perf_frames.rs`, not a test; acceptable as the card defines the budget there, but no test guards the concatenated galley's equivalence to a direct layout (cursor placement, row count, galley size) which the perf win depends on (`Galley::concat` with a single dummy section).




