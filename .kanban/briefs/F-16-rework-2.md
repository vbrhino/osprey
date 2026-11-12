# F-16 — Snippets

You implement card F-16 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-16-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Editor helpers.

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
`src/ui/editor.rs`, `src/ui/settings.rs`, `src/store/settings.rs`.

## Acceptance criteria
- [ ] `sel<Tab>` inserts the template with the cursor on the first stop (tested)
- [ ] a user snippet survives restart
- [ ] no expansion inside a string or comment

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
# F-16 review — test-coverage, round 1

`cargo test -q`: 1373 passed, 0 failed.

## Findings

1. src/ui/editor.rs `snippet_candidates` / popup merge — "shown in completion" (card scope) has no test. Nothing asserts that a snippet candidate appears in the popup. Nothing checks that snippets sort before catalog candidates, that an exact match comes first, or that the list is truncated to LIMIT. Break the merge and every test still passes. Add one test that types `se` with a catalog and asserts the first candidates are the snippets with detail `snippet`.
2. src/ui/editor.rs `parse_template` — no direct test. The `$0`-visited-last rule is the contract stated in the Snippet doc. The only multi-stop test uses `sel` ($1,$2,$0), and it checks stop 1 and stop 2, never `$0`. Break the `0 -> 10` mapping, the sort, or `$` followed by a non-digit and nothing fails. Add a pure unit test: `$2 a $1 b $0`, a literal `$` with no digit, and a template with no stops (the cursor goes to the end).
3. src/ui/editor.rs `follow_stops` / `set_text` — the second-stop test covers only insertion before the stop. Not covered: a deletion (the `saturating_add_signed` negative path). Not covered: `set_text` clearing stale stops, so a Tab after loading a new buffer would jump to an old offset. Not covered: a Tab past the last stop falling through to the normal Tab. Add one test for the `$0` visit and the Tab after it, and one for `set_text`.
4. src/ui/editor.rs `snippet_word` dotted guard — `t.sel<Tab>` must not expand, and it has no test. An expansion on a qualified name would rewrite a column or table reference.
5. src/ui/editor.rs `snippets_for` / engine scope — only one direction is tested: a built-in `sel` does not expand in a Redis editor. Not tested: a user snippet of engine X offered in an editor of engine Y. This is the per-engine-list criterion, and the user-snippet engine filter is its only guard. Not tested: the Redis or Elastic built-ins expanding in their own editor.
6. src/ui/settings.rs `saved_snippets` / `show_snippets` — "editable in settings" is untested. The rule that drops rows with an empty abbreviation or template is a pure helper with no test. Add a test: a half-typed row is not emitted, a complete row is.
7. src/ui/app.rs, src/ui/app/ai.rs — "survives restart" is tested at the store level only (good). Neither the load into `Settings` at startup nor the `SettingsAction::Snippets` -> `set_snippets` write path is exercised. A dropped match arm or a missing `settings.set_snippets(..)` at startup would lose snippets on restart, with the store test still green. Test whatever seam exists for the App load, or at least `Settings::set_snippets` -> `snippets()`.
8. src/store/settings.rs `snippets()` — the tolerance paths are untested: unreadable JSON, a non-array value, and an entry with a bad engine or a missing field (silently dropped). The doc comment promises this behaviour. A corrupt row must not make the editor fail to load.
9. src/ui/editor.rs `tab_does_not_expand_inside_a_string_or_comment` — the assertion `!contains("FROM")` also passes if Tab did nothing, or if the typed text is gone. Assert `editor.text == text`. `tab_expands_after_a_closed_string...` covers `''` escapes but not `]]` or `""` escapes. The case-insensitive match is covered only by the `SEL` user snippet, with the lowercase typed word.

Minor, no action: `type_and_dismiss` and `tab_expands_an_abbreviation_when_the_popup_is_closed` are good. The first test is a real regression guard for the cursor on the first stop. Criteria 1 and 3 are covered. The gaps are the "shown in completion" and "editable in settings" scope items, and the criterion 2 wiring outside the store.




