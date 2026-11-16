# Y-33 review — test-coverage — r2

Checked `git diff 4ba1cd8..HEAD`. `cargo test -q --lib pulsar`: 51 passed. `cargo test -q --lib profiles`: 69 passed. fmt and clippy not run.

## r1 findings

1. Re-mint after expiry: fixed. `worker.rs` `a_token_past_its_lifetime_is_minted_again` uses a 1 s token and shows a second mint, the `tok-2` bearer on the broker, and no third mint.
2. `expires_in` branches: fixed. `token.rs` `a_lifetime_is_defaulted_respected_and_clamped` covers missing, clamped and zero. The odd `min` expression is gone.
3. `Token` `Debug`: fixed. `a_token_prints_stars_and_never_its_value`.
4. Secret and bearer in errors: fixed. `a_failed_connection_never_repeats_the_secret_or_the_bearer` checks the events' `Debug` for the secret, the bearer and the basic-auth form. The silent-listener test also asserts no secret.
5. Timeout: fixed. `a_broker_that_stays_silent_fails_within_its_timeout` uses an accepting, silent listener with a 1 s budget and asserts the host, "no answer from" and elapsed < 5 s.
6. Traversal and escapes: fixed. `readonly.rs` has new tests for `..`, `.` and escaped dot segments (asserting the `..` branch's message), and for `//` and `%2F`. The gate gained a check that escapes cannot change the segment count.
7. Query keys: fixed. `every_query_key_of_a_request_is_judged` covers a forbidden key behind an allowed one, a key with no value, case, an escaped key, and an allowed key on an entry that allows none.
8. Dead non-GET branch: fixed. It is removed, and the gate test covers the non-GET methods.
9. `credentials.json`: fixed. The bool message is gone. New tests cover the wrong shape, each missing field and an empty issuer, with every field unchanged afterwards. Also covered: camelCase keys, `token_url`, a trailing newline and a missing audience. The secret-out-of-row assertion via `prepared` stays.
10. App tests: fixed. New tests cover `auth None` with no issuer and no secret, an explicit audience, and query, cancel and disconnect routing to the Pulsar thread.
11. Live version assert: tightened to digits plus `.`, so a hostname no longer passes. No wrong-URL live case, but the criterion is now met by the unit timeout test.

## New defects from the fixes

None found. The new tests look deterministic. The 1.1 s sleep sits above the 0.5 s renewal point. The redirect test, `max_redirects(0)`, is a real safety addition and is tested.

VERDICT: accept

KANBAN-DONE Y-33
