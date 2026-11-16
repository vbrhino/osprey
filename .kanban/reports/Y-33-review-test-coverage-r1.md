# Y-33 review — test-coverage — r1

Criteria checked against `git diff build...HEAD`. Not run: fmt/clippy/test. Cargo.toml/Cargo.lock are unchanged, so the `cargo tree` criterion holds without a test.

## Findings

1. src/pulsar/worker.rs:564 (`authorize`) — no test mints again after expiry. The criterion says "mints again after expiry". `token.rs` only checks `Token::usable` with shifted `Instant`s. Nothing drives the worker with an expired token. A bug that dropped the `usable` check in `authorize`, or never replaced `open.token`, would pass every test. Needs a worker test with a short `expires_in` (for example 1–2 s, renewed at half) that shows a second mint and the new bearer on the next request.

2. src/pulsar/token.rs:80-86 — the `expires_in` branches are untested. This covers a missing `expires_in` (the 300 s default), a value above 86 400 (the clamp), and `0`. The `usable` test only covers 60 and 3600. A regression to a zero lifetime (a mint per request) or an overflow panic on a huge `expires_in` goes unnoticed. The `unwrap_or_else(|| LONGEST.min(UNKNOWN))` is also odd, and no test would catch it going wrong.

3. src/pulsar/token.rs:33 — `Token`'s `Debug` prints `***` and no test pins it. `debug_prints_the_client_secret_as_stars` covers `PulsarConfig` only. The criterion "never appears in `Debug` (`***`)" includes the bearer. Worker state (`Broker`, `Event`) may derive `Debug` over a `Token`. Add `format!("{token:?}")` without "tok".

4. src/pulsar/worker.rs:248-273 — "the secret never appears in an error/log" is tested for mint errors only. The broker 401 error, transport errors and `Broker` `Debug` are never checked for `hunter2` or the token value. `a_broker_that_refuses_the_new_token_fails_the_query_once` and `a_refused_token…` have the secret in config but do not assert it is absent from `message`.

5. src/pulsar/worker.rs:668 (`connect_to_a_closed_port_names_the_broker`) — the criterion "within the connect timeout" is untested. A closed port fails at once through ECONNREFUSED, so the test never meets a timeout. `test_connect_within(config, timeout)` takes a timeout parameter but has no caller with a short one. Nothing tests a listener that accepts and stays silent, or the `no answer from … within N s` message. Raising `TIMEOUT` or dropping `timeout_global` would pass. The live test file has no wrong-URL case either. Add a silent-listener test with a 300 ms timeout asserting the elapsed time and that the host is in the message.

6. src/pulsar/readonly.rs:246-249 — the traversal and escape cases are weak. `"/admin/v2/tenants%2e%2e"` decodes to `tenants..`, which is merely off-list; it does not exercise the `..` segment check. Missing cases:
   - `/admin/v2/tenants/%2e%2e/%2e%2e/admin/v3/x` (an escaped `..` segment)
   - a `%2F` inside a segment (the gate decodes and splits, the broker may not)
   - a `.` segment
   - a doubled slash
   Deleting the `..` branch passes all tests. The gate is the card's safety core.

7. src/pulsar/readonly.rs — the query check has no positive or edge tests beyond the one `examinemessage` happy path:
   - An allowed key plus a forbidden key in one query (`?initialPosition=latest&authoritative=true`) is not covered. A bug that checks only the first pair would pass.
   - A key with no `=` (`?authoritative`) is not covered.
   - Case (`?Authoritative=true`) is not covered.
   - A disallowed key on an entry with an allowed list is not covered.

8. src/pulsar/worker.rs:250 — the worker's own "refuses every non-GET before any socket" branch is not independently tested. The `check` call is first and already refuses non-GETs, so the second `if req.method != Method::Get` is unreachable. The worker test uses `DELETE` and stops at `check`. Either remove the dead branch (no test can reach it) or test it. As written it is an unexercised duplicate guard.

9. src/ui/profiles.rs:2091 — `a_paste_that_is_not_credentials_json_is_refused` has `assert!(form.error.is_some(), "{}", form.error.is_some())`, a message that prints a bool. Minor, but the failure output is useless. More important: `parse_credentials` has no direct tests for its variants. These include a missing `audience` (the `unwrap_or_default` path), a missing field of the three required ones, valid JSON of the wrong shape, and a JSON paste with a trailing newline. Only the happy path and "token=abc" are covered. Also, no test that the secret reaches the credential store: `prepared(true)` is checked, but the actual `save` path that stores the password is not. The App test seeds the password by hand.

10. src/ui/app/tests/pulsar.rs — one test only. Not covered:
    - A Pulsar profile with no password (`auth None`) must send an empty issuer and no secret.
    - The `audience` set explicitly must pass through (only the empty-to-`pulsar` default is shown).
    - A Pulsar tab's disconnect, query dispatch and cancel routing to the Pulsar thread are untested.

11. tests/live_pulsar.rs — all `#[ignore]`d, and no wrong-URL/timeout case (see 5). It does not assert `Pulsar 4.0.4` literally. Confirm `connect_shows_the_broker_version` checks the exact banner shape rather than a prefix (not verified here).

## Tests that catch no plausible bug

- src/ui/app/tests/pulsar.rs: the `"the URL as pasted"` and similar message-only asserts duplicate `protocol.rs::a_url_host_is_the_base_url_as_given`. The app-level value is the thread routing, which is fine; the config-field asserts add little.
- src/pulsar/console.rs `a_path_keeps_its_leading_slash` and similar parse-trivia tests restate the implementation; low value but harmless.

VERDICT: rework

Rework reasons: findings 1, 3 and 5 are criteria written into the card ("mints again after expiry", "Debug `***`", "within the connect timeout") with no failing test. Finding 6 weakens the proof for the read-only gate's `..` handling.

KANBAN-DONE Y-33
