# Y-04 review — test-coverage (r2)

Ran: fmt, clippy -D warnings clean; `cargo test --lib` 1524 pass. Fix commit 1d5d9dc (tests + one ES unit test only; no behaviour change).

## r1 findings

1. typed password wins — fixed: `a_typed_password_beats_the_stored_one_and_nothing_is_saved` asserts AUTH carries the typed secret.
2. store errors — fixed: `a_store_that_cannot_answer_…` and `a_locked_vault_…` assert the message and that the stub got no connection.
3. new unsaved profile — fixed: `a_new_nameless_profile_tests_but_does_not_save`.
4. `prepared`/`validate(named)` — fixed for the named flag (nameless tests, Save still refuses) and a blank host (reason shown, no connect). ES userinfo split through the new path stays untested; unchanged logic moved from Save, not blocking.
5. nothing saved — fixed: profile count unchanged, stored password unchanged, form open.
6. refused login keeps form — fixed: `a_refused_login_shows_the_error_and_keeps_the_form` (WRONGPASS stub, error text, form and name kept).
7. field clearing — fixed: `typing_a_password_clears_the_shown_result` covers `password` in `fields()`. `database`/`api_key` still uncovered; minor.
8. stale result — fixed: the reopened form runs its own test and ends cleanly.
9. button off while running — fixed: slow stub, second click, exactly one PING.
10. `version_text` — fixed: Elasticsearch, OpenSearch, missing number. Cluster-name suffix and the `Connected: …, N ms` format remain covered only by the ignored live tests; minor.

No new defects in the added tests (each fails on a plausible regression; stub timings 600 ms vs 5 s deadline are safe).

VERDICT: accept

KANBAN-DONE Y-04
