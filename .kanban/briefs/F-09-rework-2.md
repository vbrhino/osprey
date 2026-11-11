# F-09 — Open and save .sqlplan files

You implement card F-09 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-09-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Plans (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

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
`src/ui/plan_view.rs`, `src/ui/app/**`, `src/model/plan.rs`.

## Acceptance criteria
- [ ] a saved file is the XML as received
- [ ] opening needs no connection; malformed XML shows a message, no panic (tested)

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

### code-guidelines
# F-09 review — code-guidelines (r1)

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean.

Findings:
- src/ui/app/plan_file.rs:60,63 — `PlanFiles.documents` is never pruned when a tab closes (`Tabs::close` knows nothing of it) — every closed tab keeps its showplan XML for the app's life; remove entries on close (or key the bytes on the tab itself).
- src/ui/app/plan_file.rs:~137 — `save_plan_to` clones all documents (`.cloned().unwrap_or_default()`) just to loop — needless copy of potentially large XML; borrow, collect the first error, then set `plan_error` after the loop.
- src/ui/app/plan_file.rs:~186-203 — `decode` copies the input again (`rest.to_vec()`, `bytes.to_vec()`) before `String::from_utf8`; use `std::str::from_utf8(..).map(str::to_owned)` / return `Cow<str>` (the buffer is then copied once, not twice). Also `as_chunks::<2>().0` silently drops a trailing odd byte of a UTF-16 file; reject it instead.
- src/ui/app.rs:~784 — `xml.iter().map(|d| d.as_bytes().to_vec()).collect()` allocates a second copy of every document per Plan event; hand `keep` the strings (or `into_bytes` where `xml` is owned).
- src/ui/app/plan_file.rs:20-24,31-48 — `Dialog` doc says "a test replaces them" but no test does (tests call `open_plan_file`/`save_plan_to` directly); `open_plan_dialog`/`save_plan_dialog` and the replaceable fn pointers are untested indirection. Fix the comment or add the test.
- src/ui/app/view.rs:162 — `show_menu` is added without a blank line before its doc comment (follows the file's local style, but diverges from the rest of the impl) — nit.




### test-coverage
# F-09 review — test-coverage (r1)

Tests run: 1122 pass. Three new tests cover the two criteria's main paths (verbatim save, UTF-16 open + no server command, malformed/missing file → message, no tab). Gaps below.

## Findings

1. src/ui/app/plan_file.rs:195 (`decode`) — only the UTF-16 LE BOM branch is tested. UTF-16 BE (`FE FF`), UTF-8 BOM (`EF BB BF`) and invalid-bytes errors are not. A swapped endian flag or a BOM not stripped (parse fails on U+FEFF) would pass the suite. SSMS/DBA files in UTF-8+BOM are common. Add table test over the four encodings plus invalid UTF-8 / lone UTF-16 surrogate → Err (malformed criterion, "no panic").
2. src/ui/app/plan_file.rs:80-100 — the "holds no statement with a plan" branch is untested. A well-formed XML that is not a showplan (e.g. `<root/>`) or a showplan without statements must give a message and no tab. If the `is_empty` guard is dropped, an empty plan tab opens and no test fails. Also, the malformed test uses truncated XML only; add a non-XML / binary file (invalid UTF-8) case through `open_plan_file`.
3. src/ui/app/plan_file.rs:177 (`numbered`) and 143-160 (multi-document save) — pure helper and the `-2`, `-3` naming are untested. Both branches (with/without extension, index 0 unchanged) and a save of a tab with several batches (each file byte-exact) are unasserted; an off-by-one (`index` vs `index + 1`) would overwrite the first file or lose plans silently.
4. src/ui/app/plan_file.rs:166 (`is_plan_file`) / 74-82 (`open_dropped_plans`) — drop is half of the card's scope ("drop a .sqlplan") and has no test: neither the case-insensitive extension check (`.SQLPLAN`) nor that non-plan drops are ignored nor that several drops open a tab each. Pure helper `is_plan_file` is directly testable; `open_dropped_plans` can be tested by feeding `raw.dropped_files` into a `Context`.
5. src/ui/app/plan_file.rs:140-153 — failed write path (`saving the plan to … failed`) untested; save into a non-existent directory should set `plan_error` and not panic. Also `plan_error = None` after a successful save is unasserted.
6. src/ui/app/plan_file.rs:64-69,131-137 — `open_plan_dialog` / `save_plan_dialog` and the injectable `Dialog` seam have no test. The seam exists for tests but is never used: cancel (`None`) → nothing opened/written, and a chosen path → opened/saved, are unverified wiring.
7. src/ui/app/plan_file.rs:121 (`plan_is_savable`) — only the true case is asserted. Untested false cases: a tab with no plan, and a tab whose plan was replaced/cleared by a later run (documents kept in `keep` are overwritten per Event::Plan; check that a rerun with no plan does not leave a stale savable document — `keep` is only called when plans arrive, see app.rs:783). Button visibility depends entirely on this.
8. src/ui/app/tests/plan.rs (open test, ~l.612) — success test does not assert a tab was *added* (count +1) nor that an existing tab holding results/plans is left untouched; a regression that overwrites the active tab would pass. Also `app.plan_error` is not asserted `None` after a successful open following a failed one.
9. src/ui/app/tests/plan.rs (malformed test) — does not assert `app.tab` / results view unchanged, and the "missing file" half asserts only the file name in the message, not that the OS reason is included. Minor.

## Verdict

Criteria "saved file is XML as received" and "no connection / malformed shows message" each have one passing test, but decode branches, the no-plan branch, multi-document save and drop handling — all part of the stated scope — are unguarded.




