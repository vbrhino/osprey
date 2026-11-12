# T-06 review: test-coverage, round 1

Checked: `git diff build...HEAD`; `grep -rn 'crate::db\|crate::sql' src/kv src/es` (empty, rc=1); `cargo test -q` (green); `git diff build...HEAD --stat -- tests examples src/ui/app/tests` (empty).

Findings:
- src/model/filter.rs:148-180 — `Filter::new` / `Filter::on_value` moved here, but no test lives next to them. Default operator per `ValueKind` (Bit gives "1", Date gives AtLeast) and the exclude/NULL matrix are asserted only indirectly: `sql/table_query.rs` tests (~l.207, 353-363), `ui/app/tests/*`. A bug is still caught, so this is minor. The tests do not follow the code to its new home.
- (src/engine/event.rs, src/sql/readonly.rs) — `Refused` Display text "read-only connection: {0}" is asserted nowhere (grep finds only comments). Moving the type could silently change the message. Nothing in the card's criteria requires it. Minor.
- AC1 (no `crate::db`/`crate::sql` in `src/kv`, `src/es`) has no automated guard. Only a manual grep. A later import regresses silently. Acceptable for a move-only card; a test or CI grep would be needed to keep it.

No test is stale or redundant. The existing tests still compile and pass via the re-exports, which is what the move needs. The card changes no behaviour; no new behaviour is untested. Gaps above are minor, not defects.

VERDICT: accept
KANBAN-DONE T-06
