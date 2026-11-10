# P-08 review — test-coverage r2

r1 findings:
- Column order: fixed — `dbo.o (b, a)` asserted as `["b","a"]`, not alphabetical; kind asserted too (Table, View for `dbo.v_o`).
- Live `DefinitionFailed`: fixed — `an_object_that_is_not_there_fails_the_definition_it_was_asked_for` checks request_id 3 and the object name in the message.
- Optional view-kind point: covered by `dbo.v_o` as `ObjectKind::View`.

No new defect from the fix (setup helpers assert QueryDone; `dbo.o` only created by one test).

VERDICT: accept

KANBAN-DONE P-08
