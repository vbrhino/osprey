# P-25 — AI context: the app state the AI may see

You implement card P-25 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-25-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ai/context.rs` as in `.kanban/architecture.md` (section AI).

## Boundaries
Only `src/ai/context.rs`.

## Acceptance criteria
- [ ] `tables` = catalog objects named in the SQL (via `identifier_at`-style matching on tokens: `[s].[t]`, `s.t`, bare `t` matching any schema, dbo first), each with columns and types, at most 30 objects
- [ ] `result` is `None` when `include_rows` is false, whatever `result` holds; else columns + `row_count` + at most 50 rows, each cell cut at 200 chars with `…`
- [ ] no password, host or user name ever appears (the input has none; a test builds a context and asserts the rendered text holds only what the input gave)
- [ ] `render` is deterministic: sections `## Database` (server, database, environment, read-only), `## Schema` (tables as `CREATE TABLE`-like lines), `## SQL` (fenced), `## Selection`, `## Last error`, `## Result`; empty sections omitted; schema first so it can be cached
- [ ] result rows render as a Markdown table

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
# P-25 review — test-coverage, round 1

Scope: `git diff build...HEAD` = `src/ai/context.rs` only. `cargo fmt --check`, `clippy -D warnings` clean; 15 context tests pass.

## Findings

- `src/ai/context.rs:435,443,352` — case-insensitive matching untested: every fixture writes SQL and catalog in the same lower case (`orders`/`orders`, `[order]`/`order`). Swapping any `eq_ignore_ascii_case` for `==` (name filter, schema filter, `dbo`-first sort, dedup) keeps all tests green. T-SQL users write `FROM Orders`, `DBO.Orders`, `[Sales].[Orders]`; a case-sensitive regression silently empties `## Schema`. Add one test: `SELECT * FROM Sales.Orders JOIN Customers` against lower-case catalog with a `DBO` schema row, asserting the objects, dbo first, and no duplicate for `orders`/`ORDERS`.
- `src/ai/context.rs:834-849` — the test comment says "the rows left out are named", but the fixture has 2 rows, so `result_mark`'s `(n of m rows)` line (`:562-569`) is never rendered by any test. Deleting it, or printing `row_count` twice, passes. That note is the only place the model learns the table is partial. Render the 60-row summary from `rows_and_cells_are_cut_to_their_limits` and assert `\n(50 of 60 rows)\n`; also assert a 50-row result has no such line.
- `src/ai/context.rs:799-832` — section-order test checks only that headings appear in order, not what's under them. Swapping `selection` and `last_error` content, rendering the error fenced as `sql`, or dropping the selection text all pass. `assert_eq!(text, context.render())` (`:816`) catches nothing: `render` is a pure function over a struct with no hash maps, so rendering twice can't differ. Replace both with one exact-string golden of the full six-section render. That pins order, content, fences, the blank-line separators and determinism together.
- `src/ai/context.rs:520-527,501-503,508-509` — `schema_line` branches untested: VIEW/PROCEDURE/FUNCTION kind words, an object without columns (no `()`), a column with empty `detail`. Mapping `View => "TABLE"` or emitting `()` for a column-less procedure passes. The AC requires "tables as CREATE TABLE-like lines" for every named object, so views and routines are in scope. One test with one object of each kind, asserting the lines, covers it.
- `src/ai/context.rs:865-895` — the `ConnConfig` half of the privacy test is theatre: `config` is never passed to `build` (`ContextInput` has no field for it), so the `!text.contains(host/user/password)` loop can't fail, and the exact `assert_eq!` before it already proves the AC. Drop `config` and the loop, or say in the comment that the type is the guard and the exact render is the proof. Leaving it in suggests a protection the test doesn't give.
- `src/ai/context.rs:270-277,309` — the blank-input filters are untested: whitespace-only `selection`/`last_error` become `None`, and whitespace-only `sql` omits `## SQL`. Removing either `.filter(|t| !t.trim().is_empty())` passes, and the model then gets an empty `## Selection` block, which `render_omits_empty_sections` says must not happen. Extend that test with `selection: Some("  ")`, `last_error: Some("\n")`.
- `src/ai/context.rs:756-772` — cell-cut boundary unasserted: only 250-char cells are tested. An off-by-one that also cuts a cell of exactly 200 chars (`count() >= 200` style, or `nth(199)` + `…` of 200) is caught only in the second form. Add a 200-char cell that must stay intact and a 201-char one that gets `…`.

Minor, no rework on their own:
- `:421-426` — `]]` → `]` and `""` → `"` unquoting, and `"double quoted"` identifiers in general, have no test.
- `:574-578` — `\r\n` and lone `\r` folding untested; only `\n` is covered.



