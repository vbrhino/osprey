# P-15 implement — round 3 (rework: code-guidelines r2 findings)

Branch `kanban/P-15`, only `src/ui/complete.rs` touched. Targeted edits on top of `56212a7`; no test
deleted, renamed or changed (test module untouched: 16 passed + 1 ignored, same as r2).

## Commits

| commit | finding |
| --- | --- |
| `f4ab2f3` | must 2 — `statement` returns the sub-slice |
| `1c495b4` | must 1 + should (schema clone) — `trigger` hands the objects to `complete` |
| `56f20f4` | must 3 — one `word_start` |
| `6493e78` | should — `unquote` returns `Cow` |
| `bd209c7` | should — `trigger` slice pattern; `Match::candidate(self)` |

## What changed

- **must 1 — double catalog scan (`trigger` → `named(..).is_empty()`, then `complete` → `named` again).**
  `Trigger::Columns(String)` → `Trigger::Columns(Vec<&'a CatalogObject>)`: `dot_trigger` calls `named`
  once and hands the objects to `complete`. `named` now has exactly one call site.
- **must 2 — `statement` copied the token vector.** `fn statement<'a, 't>(tokens: &'t [Token<'a>])
  -> &'t [Token<'a>]` returns `&tokens[since..]`; `complete` keeps the `Vec` from the lexer in a local
  (`scanned`) and works on the slice. The helper that re-reads the tokens behind an unterminated `[x`
  is renamed `scanned` → `tokens_before` (the local took the old name).
- **must 3 — the backward word scan written three times.** New `word_start(text, index)`; used by
  `word_before`, `part_before` and `word_around`. `open_before` is left as is: it walks back over
  bracket characters and steps two chars over an escaped closer, so it shares nothing with a word scan.
- **should — `Trigger::Objects(Option<String>)` cloned a schema.** Now `Option<&'a str>`, passed
  straight to `objects_in`.
- **should — `unquote` always allocated.** Returns `Cow<'_, str>`: borrowed for a plain word and for a
  quoted name without an escaped closer, owned only when a `]]` / `""` has to be folded. `Reference`
  fields are `Cow<'a, str>` (so the statement's references allocate nothing); `identifier_at` owns its
  parts at the end, where the public signature asks for `String`.
- **should — the `.` chain and `*tokens.get(tokens.len().checked_sub(2)?)?`.** `trigger` is now one
  `match` on slice patterns (`[.., before, last] if is_dot(last)` / `[.., last] if …` / `_`), with the
  dot branch in `dot_trigger`. New `is_dot` / `is_comma` replace the repeated
  `kind == Punct && text == "."` comparisons; `dotted` folded into `is_dot`.
- **should — `Match::candidate(&self)` called on consumed values.** Now `fn candidate(self)`.

No behaviour change: no test was touched and none needed changing.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green — clippy: no warnings; `cargo test -q`: 306 passed, 0 failed, 4 ignored (plus 22 ignored live
tests and 2 integration tests). Ignored perf test in release
(`cargo test --release --lib ui::complete -- --ignored`) passes; best of 20 runs per case:
`SELECT * FROM ` 11.3 µs, `… FROM table_1 a, table_2 b WHERE umn_1` 11.9 µs, `… FROM table_1 c WHERE c.`
6.9 µs (was 13.1 / 14.4 / 13.9 µs before this round; bar 2 ms).

## Left open

- `open_before` keeps its own backward walk (see must 3 above).
- Nothing else from the r2 list is outstanding; the public surface (`Candidate`, `complete`,
  `identifier_at`) is unchanged and still matches `.kanban/architecture.md:575-583`.

KANBAN-DONE P-15
