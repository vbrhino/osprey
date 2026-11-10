# P-32 review — architecture (r1)

Diff: `git diff build...HEAD` — `src/db/catalog.rs`, `src/ai/runner.rs`.

- src/ai/runner.rs:630-642 — idle-timeout test retimed (300 ms→1 s, sleeps 0.15→0.4 s) in a module the card never names; unrelated to definitions. Scope says nothing else changes. Belongs in its own card.
- src/db/catalog.rs:207,225-228 — `OBJECT_DEFINITION(OBJECT_ID(@P1))` replaced by an `OUTER APPLY` on `sys.sql_modules`, a second change to the definition query. Card scope: only the missing `GROUP BY i.name`; "any other change to the definition or catalog queries" is out of scope. Not needed to fix error 8120. If the live acceptance tests really required it, the card must be re-scoped or the change split out and justified; as delivered it is undeclared scope growth. It also adds one more `{db}`-qualified reference (test count 7→8).
- .kanban/architecture.md:299 — public doc comment of `definition_query` still says `OBJECT_DEFINITION`; stale if the sql_modules change stays. Signature itself is unchanged (OK).
- `GROUP BY i.name` fix itself (catalog.rs:224) is minimal and correct; signature, threading and module boundaries untouched; no new abstractions.

VERDICT: rework

KANBAN-DONE P-32
