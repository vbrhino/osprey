# Y-44 review — architecture (r1)

Scope respected: only reply.rs, grid.rs, view.rs, tests, perf example touched; no Cargo/mod changes; no threading change. clippy clean.

Findings
- src/es/reply.rs:60 (`scores`) — walks the whole body, `filter`/`must_not`/`aggs`/`highlight` included. `IndexQuery::console` (index_query.rs:56-60,176-178) puts chip clauses (`match` for a Like on a text column, `match_phrase` for Equals) under `bool.filter`, which ES does not score. Result: a filter chip on a text field, with no search text, shows a `_score` column of constant 0.0 — the decoration the card removes. Also false-positive on any field literally named `match`/`fuzzy`, and on a `match` inside `aggs`. Fix: only count clauses reached via `query` outside `filter`/`must_not` (or at least skip those keys); add a test for the filter-only `match` body.
- src/ui/grid.rs `array_summary` — singular is `strip_suffix('s')` on the field: `status`→`1 statu`, `address`→`1 addres`; plural of an `s`-ending field is kept as-is. Cosmetic, but visible in real indexes; consider only stripping for `…ies`/plain `…s` not ending `ss`/`us`, or leave singular unchanged when unsure.
- src/ui/grid.rs `column_widths` (pub) gains a `documents: bool` param, and `GridView` a `documents` field; `.kanban/architecture.md:457,916` still show the old signature/struct. Doc drift in the contract the card must implement exactly (card changed a fixed public signature; confirm it was allowed, else update architecture.md).
- src/es/reply.rs hits shaping — `_index`/`_score` suppression applies to every `shape` caller (console tabs too), not just index tabs; consistent with the card text, only noting it changes console output for `_search` consoles.

VERDICT: rework

KANBAN-DONE Y-44
