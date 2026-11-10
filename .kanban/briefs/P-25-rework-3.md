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


## Rework round 3: fix these review findings (your code is on this branch)

### test-coverage
# P-25 review — test-coverage, round 2

Scope: rework commit `ed082b4` against round-1 findings. `cargo fmt --check`, `clippy -D warnings` clean; 19 context tests pass.

## Round-1 findings

| # | Finding | Status |
|---|---------|--------|
| 1 | case-insensitive matching | partly fixed, see below |
| 2 | `(n of m rows)` note | fixed: `\n(50 of 60 rows)\n` asserted, a 50-row result asserts no note |
| 3 | headings-only order test, twice-render trivia | fixed: `render_of_a_whole_session` exact golden |
| 4 | `schema_line` kinds, no columns, empty detail | fixed: `every_kind_of_object_is_described` |
| 5 | `ConnConfig` theatre in the privacy test | fixed: removed, comment states the type is the guard |
| 6 | blank selection, error and SQL | fixed: `render_omits_empty_sections` covers all three |
| 7 | 200/201 cell boundary | fixed: `a_cell_is_cut_after_two_hundred_characters` |
| minor | `]]`, `""` unquoting, `\r\n`, `\r` | fixed |

New behaviour in the fix: `render` now emits `## Database` when only `read_only` is set (`:288`). Tested both ways (`- read-only: yes` alone; `read_only: false` + blank input → `""`). No defect.

## Findings

- `src/ai/context.rs:440` (test `names_match_whatever_case_they_are_written_in`, `:682-701`): the schema filter's case-insensitivity is still not pinned, and round 1 named it explicitly. The only qualified reference written in another case is `Sales.Orders`. The bare `Orders` in the same SQL already brings in `SALES.Orders`. Swap `object.schema.eq_ignore_ascii_case(&schema.text)` for `object.schema == schema.text` and `Sales.Orders` matches nothing, yet the expected list is unchanged, so the test stays green. No other test qualifies a name in a case different from the catalog's.
  - Effect: `FROM Sales.Orders` against catalog schema `sales` would silently drop the table.
  - Fix: one qualified-only case, e.g. `SELECT * FROM Sales.Orders` against `[object("SALES", "Orders"), object("dbo", "Orders")]`, asserting exactly `[SALES.Orders]`.
  - The dedup comparison (`:352`) compares catalog objects with each other, not with SQL text, so SQL casing cannot reach it. I withdraw that part of the round-1 finding.



