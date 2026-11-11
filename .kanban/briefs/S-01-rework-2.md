# S-01 — Elasticsearch: search and filters as a request

You implement card S-01 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/S-01-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
The pure translator behind point-and-click Elasticsearch search, as in the section `Point-and-click search, server health, install` of `.kanban/architecture.md`.

## Constraints
- Reuse `crate::sql::table_query::{Filter, FilterOp}` and `model::sort::ValueKind` (read `src/sql/table_query.rs`).
- Build the body as a `serde_json::Value` and serialise it pretty (2 spaces); never format JSON by hand.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/` (the default); never set `CARGO_TARGET_DIR` to a shared dir.

## Boundaries
`src/es/index_query.rs`, `src/es/mod.rs` (one line).

## Acceptance criteria
- [ ] `IndexQuery::new("orders").console(&types)` → `GET /orders/_search` + a body with `size` 1000, `track_total_hits: true` and `query.match_all`
- [ ] each row of the operator table in the architecture produces its clause (table-driven test per ES type and operator); NotEquals and IsNull go to `must_not`; the search text becomes `simple_query_string` with `fields ["*"]`, `default_operator and`, `lenient true`; an empty search and empty chips are left out
- [ ] values are JSON-escaped (a value with `"`, `\\` and newline round-trips through `serde_json::from_str` of the body); a number filter with `1; x` is refused with a message naming the field
- [ ] order: `sort` on the field; on a `text` field `<field>.keyword` when `types` has it, else `Err("\"<field>\" is full text and cannot be sorted")`; `cycle_order` asc → desc → off; `operators(es_type)` per the table, default first (tested)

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
# S-01 review — test-coverage (round 1)

Ran `cargo test -q`: 10 passed (6 new in `src/es/index_query.rs`). Findings:

1. src/es/index_query.rs:~430 (`operators_default_first`) — asserts only `[0]` and 3 `contains`/`!contains` checks. The lists per type are never asserted. AC: "`operators(es_type)` per the table, default first (tested)". Bugs that pass: `Like` added to `long`/`date`, `AtLeast` added to `keyword`, `IsNull` dropped from `boolean`, order of items 2..n changed, `date_nanos`/`constant_keyword`/`wildcard`/`match_only_text` mapped to `Other`. Fix: table-driven test comparing the full slice for one type per family.

2. src/es/index_query.rs:~215 (`clause`) — the `_ => Err("… is not available for type …")` arm has no test. Examples: `Like` on a number, `AtLeast` on text/keyword/boolean. If the arm turned into a silent skip or a wrong clause, nothing fails. Add a case per family that expects `Err` and names the field.

3. src/es/index_query.rs:~250 (`escape_wildcard`) — only `"ab"` is tested for keyword `Like`. A value with `*`, `?` or `\` is where the escaping matters (a user-typed `*` becoming a real wildcard). Remove the escape and every test still passes. Add a keyword `Like` case with `a*b?c\d` expecting `*a\*b\?c\\d*`.

4. src/es/index_query.rs:~262 (`typed`, Boolean) — `"1"`/`"0"` mapping and the invalid-value error ("is not true or false") are untested. The only boolean cases are `"true"` and `"false"`. Add `1`→true, `0`→false and `maybe`→Err naming the field.

5. src/es/index_query.rs:~395 (`bad_number_names_the_field`) — covers only `Equals` on `long` with `1; x`. The `range` paths (`AtLeast`/`AtMost` on number) go through the same `typed`, but nothing proves they refuse bad input. Other bad inputs are also untested: `abc`, a leading `+`, `NaN`. It also never asserts the message names the value or shape beyond the field. Cheap to extend: loop over ops (Equals, NotEquals, AtLeast, AtMost) × bad values. Without it, a shortcut like `AtLeast => Value::String(value)` ships unnoticed.

6. src/es/index_query.rs:~160 (bucket assembly in `console`) — never tested with search + a filter + a must_not chip together. Existing cases have one clause kind each. A bug such as putting `must_not` under `filter`, dropping a bucket when another is non-empty, or keeping only the first chip is not caught. The AC says "all of them ANDed". Add one test with search + 2 filters + 1 NotEquals + 1 IsNull, asserting all three arrays and their order.

7. src/es/index_query.rs:~330 (`search_text_and_empty_chips`) — "empty chips left out" is tested only for a `Like` chip with an empty value. Empty `Equals`/`AtLeast`/`NotEquals` (the `chip.value.is_empty()` guard covers them all) are not. An empty `NotEquals` landing in `must_not` as `term: ""` would be a real bug, and nothing catches it. Also, `IsNull` is exempt from the empty check; that is tested only with `""`. Broaden it to a loop over ops.

8. src/es/index_query.rs:~420 (`sort_on_text_uses_keyword_subfield`) — missing cases:
   - sort on a field absent from `types` (should fall through to the plain field)
   - sort on a `keyword` or `match_only_text` field
   - sort on a `text` field that is not full text because only `title.keyword` is present, with no `title`
   - `order` set together with filters (sort sits next to `query`)
   One test mixes three scenarios by mutating `query`, so a failure is harder to pin down. `match_only_text` is also `Family::Text`, so the same Err path should be asserted for it.

9. src/es/index_query.rs:~445 (`cycle_order_walks_three_states`) — missing the transition desc on field `a` → click `b` (must restart at asc, not stay desc). Only asc→`b` is covered. The `_ =>` arm with `Some((_, true))` and a different field is the case a `take()`/guard mistake would break.

10. src/es/index_query.rs:~275 (`operator_table_clauses`) — covers few types in the family match: no `float`/`scaled_float`/`unsigned_long`, no `constant_keyword`/`wildcard`/`match_only_text`, no `date_nanos`. A typo in one `family()` string arm passes. Unknown field (column not in `types` → `""` → `Other`) is also untested. Cheap: add rows or a separate `family` test via `operators()`/`clause` for each listed type name.

11. src/es/index_query.rs:~340 (`values_are_json_escaped`) — AC says a value with `"`, `\` and newline round-trips through `serde_json::from_str` of the body. The test does round-trip, but `Equals` on keyword and the search text are the only carriers. `Like` (`match`/`wildcard`), `match_phrase` and a `"` inside a field name are not exercised. Weak, not wrong. Optional.

12. `size` — `IndexQuery.size` is public, but no test sets it to a non-1000 value to prove the body reads the field instead of a literal. Minor.

Redundant or trivial tests: none. Every present test guards a real behaviour. The problem is gaps, not noise.



