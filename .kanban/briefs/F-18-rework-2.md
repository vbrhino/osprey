# F-18 — Syntax highlighting

You implement card F-18 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-18-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Editor helpers (removes syntax highlighting from deferred scope).

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. Seed data:
`examples/seed_fixtures.rs` (demo_shop, shop:*, shop-*).
- Live and UAT runs: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`src/ui/editor.rs`, `src/ui/theme.rs`, `examples/perf_frames.rs`.

## Acceptance criteria
- [ ] a 50 000-line script scrolls at 60 fps (perf_frames scenario ≤ 16 ms)
- [ ] a multi-line comment colours correctly when its start is off-screen (tested)
- [ ] matching bracket highlighted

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
# F-18 review — architecture facet (r1)

Checked: `git diff build...HEAD` (editor.rs, theme.rs, examples/perf_frames.rs). fmt, clippy `-D warnings`, tests pass. No change outside the three files; no `Cargo.toml`/`lib.rs`/`mod.rs` change; public `Editor::show` signature unchanged; no threading touched.

## Findings

1. src/ui/editor.rs:369-401 (`layouter`), `highlight`, `colored_job` — whole buffer is lexed and laid out, not "visible lines only" (architecture.md:1281). Cache hides it only while text, kind, width and scale stay equal. Every keystroke in a 50 000-line script re-runs `sql_spans`/`console_spans` over ~2.4 MB, copies the text twice (`to_owned` in `LaidOut` and in `LayoutJob`) and lays out all lines in the frame. `editor_scroll_50k` measures scroll only, after an unmeasured warm-up frame, so the cost is not covered. Why it matters: typing in the very script the card targets can blow the 16 ms budget; the stated architecture rule is not met. Fix: lex/lay out a window of lines around the visible range (comment/literal start state found by a cheap scan or carried per line), or at least add an `editor_type_50k` scenario to prove the frame holds.
2. src/ui/editor.rs:~1085-1100 `sql_spans`, `SQL_KEYWORDS` — hand-rolls a second T-SQL lexer (strings, `N'`, `[ ]`, `" "`, `@`, numbers, comments) beside `sql::lex::tokenize`; card says "SQL via the existing lexer". `tokenize` drops comments and errors on unterminated input, so it cannot be used as is, but nothing explains it and the two lexers can drift (e.g. `@@name`, `0x…` rules differ). Why: duplicated rules, ~550 lines of lexer + keyword table inside an already 2 600-line `ui/editor.rs`. Fix: extend `sql::lex` with a tolerant span mode that keeps comments, and reuse it; or move the highlighting into its own module and say why.
3. src/ui/editor.rs `paint_bracket_match`/`matching_bracket` — runs every frame, uncached; an unmatched bracket scans up to `BRACKET_REACH` (200 000) bytes, each step a binary search in `tone_at`. Why: constant per-frame cost for a caret next to an unmatched bracket in a big script. Fix: cache the result keyed by (caret, laid-out text) or lower the reach.
4. src/ui/editor.rs `paint_bracket_match` — `text[..byte].chars().count()` and the `from.min.x + 8.0` magic width (wrapped bracket) are O(n)/unnamed. Minor; name the constant or use the galley glyph width.

## Not findings
Tones/colours live in `ui::theme` as required; no traits or generics added; the `LaidOut` cache is one struct and justified by the scroll criterion.





### test-coverage
# F-18 review — test-coverage (r1)

Ran `cargo test -q` (green) and `cargo run --release --example perf_frames` (`editor_scroll_50k` median 0.2 ms, ok).

## Findings

1. src/ui/editor.rs `a_comment_opened_far_above_colours_the_lines_it_covers` — the AC says "start is off-screen"; the test never scrolls. It shows 300 lines unscrolled and reads colours from the whole-text galley, so it only proves that `sql_spans` handles a long block comment. That is still the right behaviour to pin, but unclosed `/* …` (runs to the end), nested `/* /* */ */` and `*/` followed by code are not covered. A regression in `block_comment_end` nesting or the unclosed case would pass. Add direct `sql_spans` tests for these. Also a second case with the comment end far below the start.

2. src/ui/editor.rs `matching_bracket` — only one forward case is tested (`(` at caret 0 with a `)` inside a string). Untested:
   - a closer before the caret, searching backward (`checked_sub` path)
   - the bracket before the caret winning over the one after it
   - nesting depth, `(a(b)c)`
   - mixed kinds `[` `{`
   - a bracket in a comment or a `[ident]`
   - `BRACKET_REACH` giving up
   - a bracket at the end of the buffer (`at < bytes.len()` guard)

   A flipped direction, a depth bug or a wrong tie-break would pass. This is a pure helper and should be tested directly with `(text, caret) -> Option<(usize, usize)>`.

3. src/ui/editor.rs layouter cache (`LaidOut`) — no test covers invalidation. Nothing checks that colours follow an edit, an engine switch (`set_engine` after a first frame) or a width change, or that `paint_bracket_match` skips when `laid_out.text != galley.text()`. A stale `laid_out` after typing or an engine change would show wrong colours and pass every current test, because each test builds a fresh `Editor` and shows it once. Add a test that shows text, changes the text or engine, shows again, and asserts the new colours.

4. src/ui/editor.rs `sql_spans` / `redis_spans` / `console_spans` / `json_spans` edge cases are untested, and the helpers are pure so they are cheap to test:
   - SQL: `--` line comment, `''` doubled quote, `N'…'`, `@var`, `"ident"`, unclosed string, non-ASCII identifiers (the byte-slicing paths)
   - redis: escaped quote `\"`, unclosed quote, `-1` / `1.5` as numbers, blank lines
   - console: multi-line `"""` literal (the `literal` state across lines), `//` comment, lowercase method, `GETX` not a method, a `-` / digit run in JSON, an unclosed `"""`

   The `"""` state machine and the escape handling are the likeliest places for a regression.

5. examples/perf_frames.rs `editor_scroll` — the warm-up `frame(false)` is outside the timings, so the cold highlight and layout of 50 000 lines is never measured. Re-layout after an edit is not measured either (`editor_type_5k` covers only 5 000 chars). The AC says "scrolls at 60 fps", so the median is the right metric, but the 0.2 ms figure is a pure cache hit. Not a defect against the AC as written. Noting it because "only visible lines laid out" (card scope) is not exercised by any test: the layouter lays out the full text, and no test asserts otherwise.

6. src/ui/theme.rs `Tone`, `tone_color`, `bracket_fill` — no test that tones map to distinct colours. A palette edit that makes `Comment == Plain` would silently defeat every `color_of` assertion in the editor tests, since they compare against `tone_color(..)` and not literals. One test asserting that all `tone_color` values are pairwise distinct would close this.

7. src/ui/editor.rs `the_matching_bracket_is_highlighted` — the `wash[1].0 - wash[0].0 > 6.0 * width` threshold is a magic distance. It does show that the string bracket is skipped, but a partner at the wrong place within that range would pass. Assert the partner's x against `pos_from_cursor` of the expected char instead.

## Verdict

Findings 2 and 3 are real gaps against the "matching bracket highlighted" criterion and the cached layout. Finding 1 is a partial gap against the "off-screen comment" criterion: the behaviour is tested, the edge cases are not.




