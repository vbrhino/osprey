# R-18 review — test-coverage (r1)

Checked: `git diff build...HEAD` (6fde74c, 160749d). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: green (949 unit passed).

AC → test map:
- Kind::Elastic label/display/port/caps/ALL: `engine/mod.rs` tests (labels pinned as store format, parse round-trip over ALL, caps table, port). Covered.
- check_read_only per request, unparsed = write: `an_es_script_is_classified_request_by_request`, `an_es_script_that_does_not_parse_counts_as_a_write` (`SELECT …` fails in `parse_console`, so a `unwrap_or_default` bug is caught). Covered.
- Backend::Es + run gate + override dialog with fake handle: `tests/es.rs` (connect cfg, read → allow_write=false, write → override dialog → allow_write=true, cancel, disconnect). Covered; the read test also catches `Backend::Es.kind()` returning the wrong kind (SQL gate would refuse `GET`).
- Form offers ES, labels, port switch: `the_elasticsearch_kind_is_offered_with_its_port_and_labels`. Covered.
- History under ES DbKey: `an_es_read_goes_to_the_es_thread_and_into_the_log`. Covered.
- Editor hint: `an_empty_elasticsearch_editor_hints_a_console_request`. Covered at Editor level.

Findings (none blocking):
- `src/ui/app/panels.rs:263` — the `tab_kind()` → `set_engine` wiring has no app-level test; deleting that line (or `tab_kind` returning `Kind::default()` for an ES link / a closed ES-bound tab) leaves every test green while an ES tab hints SQL. It sits in `show_*` code (exempt per brief), but `tab_kind` (`src/ui/app/connection.rs:277`) is a pure helper with no ES case: a test asserting `tab_kind()` is `Elastic` for an open ES link and for a closed ES-bound tab would pin it.
- `src/ui/link.rs:144` — `Backend::Es` shutdown arm is the only ES verb untested; an arm sending `Disconnect` instead of `Shutdown` leaves the ES thread alive after `on_exit`. `on_exit_ends_every_db_thread` (`src/ui/app/tests/run.rs:527`) covers SQL only; one ES fake link asserting `EsCommand::Shutdown` on `on_exit` closes the "every verb" AC.
- `src/ui/app/connection.rs:297,316` — `send_to`/`send_kv` on an ES link → `fail_unsupported` is untested (Redis has `a_redis_command_sent_to_a_sql_connection_fails_the_tab`, Explain-on-Redis). Low risk while ES caps are all false; note only.

VERDICT: accept
KANBAN-DONE R-18
