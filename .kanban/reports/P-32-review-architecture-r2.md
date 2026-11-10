# P-32 review — architecture (r2)

Diff unchanged since r1 (HEAD 841e9ae); judged against the implementer's r2 notes.

- runner.rs test retime — still outside the card's files, but test-only, and per the implementer requested by the overseer for a green `cargo test -q`. No production code touched. Resolved by that authorization.
- catalog.rs `sys.sql_modules` apply — my r1 finding was conditional on the live tests needing it. The implementer shows they do: with only `GROUP BY` the view in AC 1's test still answered `no definition` from a `tempdb` session, because `OBJECT_DEFINITION` resolves in the session's database. Same function, same file, same symptom; signature unchanged; no new abstraction. Accepted as necessary; the overseer should record the scope extension on the card.
- `.kanban/architecture.md:299` — doc comment still says `OBJECT_DEFINITION`. Overseer-owned file, not the card's; update it when the scope extension is recorded. Not a defect of this card.
- No new defect from the fixes: `GROUP BY i.name` yields ≤1 key row, `pk.line` stays NULL for keyless tables; threading and module boundaries untouched.

Note: AC 3 is not met by this card (2 plan-event live failures, reportedly identical on base, P-33). Outside this facet.

VERDICT: accept

KANBAN-DONE P-32
