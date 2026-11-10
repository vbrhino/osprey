# P-15 — implement report (r1)

## Changed

- `src/ui/complete.rs` (only file, +1060): `Candidate`, `complete`, `identifier_at` exactly as in
  `.kanban/architecture.md`, plus private helpers and `#[cfg(test)] mod tests` (10 tests, one ignored).

## How it works

- `word_before` takes the word run ending at the cursor (with the `[`/`"` that opens it); that word is the
  filter and its char range is what `complete` returns, so accepting replaces it.
- `crate::sql::lex::tokenize` runs on the text up to that word: `UnterminatedString` / `UnterminatedComment`
  → no candidates; a `--` whose line has not ended is checked separately (`in_line_comment`), because the
  lexer hides those without reporting them.
- `statement` keeps only the tokens since the last `;` or `GO`; `references` reads `FROM/JOIN/UPDATE/INTO
  <name> [AS] <alias>` (schema-qualified and bracketed names included) into `Reference { schema, name, alias }`.
- `trigger` decides: last token `.` → columns of the alias/table it names, or the objects of that schema when
  it names a schema instead; last token `FROM/JOIN/UPDATE/INTO` → objects; last token `,` at the depth of a
  FROM list → objects; else columns of the statement's objects, then tables/views, then the 150-keyword list.
- Objects insert as `[schema].[name]`, or `[name]` for `dbo`; after a typed `schema.` the schema is not repeated.
- Filter: case-insensitive prefix (class 0) before substring (class 1), stable within a class; candidates are
  only built for the `limit` that survives, so 1 000 × 20 columns stays well under 2 ms.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- fmt: no changes left; clippy: clean, no `#[allow]`, no `unwrap()`/`expect()` outside tests.
- `cargo test -q`: 299 passed, 0 failed, 4 ignored (lib) + the other suites green.
- Timing criterion: `cargo test --release --lib -- --ignored` →
  `ui::complete::tests::a_thousand_objects_complete_in_under_two_milliseconds ... ok`.
  The 22 ignored `tests/live/*` were not run: they need a server, and port 1433 is off limits here.

## Left open

- Nothing on the acceptance list. Two judgement calls for the reviewers:
  - `cursor` and the returned range are char indices (the architecture says "char index"); P-16 must use the
    same unit when it replaces the range in the editor buffer.
  - Typing inside an unfinished bracket (`FROM [dbo].[col`) still completes: the opening `[` is part of the
    replaced range. An unfinished bracket that cannot be stripped (`FROM [a[b`) yields no candidates.
- Committed on this branch as `f2e3b13`; not pushed.

KANBAN-DONE P-15
