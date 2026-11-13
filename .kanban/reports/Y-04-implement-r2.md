# Y-04 implement r2

Rework against the test-coverage review (r1). No production code changed; tests only.

## Changed
- `src/ui/app/tests/test_connection.rs`: the stub now has modes (Serve, Slow, WrongPass, Silent). New tests, one per finding:
  - typed password beats the stored one, and nothing is saved: profile count, stored password and open form all unchanged (findings 1, 5)
  - a store that errors fails the test without connecting (2)
  - a locked vault shows "Unlock the vault" and does not connect (2)
  - a new, nameless profile tests with no store call and no AUTH; Save still refuses it (3, 4)
  - a blank host shows its validation reason and does not connect (4)
  - a refused login shows "Password authentication failed" and the form stays open with its values (6)
  - typing in the password field clears the result (7)
  - the button is off while a test runs: two clicks produce one PING (9)
  - closing the form while a test runs: now also checks that the reopened form's own test ends, and the fragile "error" check is removed (8)
- `src/es/worker.rs`: unit test of `version_text`: Elasticsearch, OpenSearch, and a version without a number (10).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1524 lib tests pass).

## Open
- Finding 4, the Auth::None clearing and ES userinfo split through `prepared(true)`, has no test of its own. It would mean testing a private helper.
- Finding 10's `test_connect` cluster-suffix formatting is covered only by the ignored live ES test.

KANBAN-DONE Y-04
