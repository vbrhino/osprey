# Y-33 — implement r2

Rework of the three r1 reviews (architecture: rework · code-guidelines: accept · test-coverage: rework).
Five commits on `Y-33`, 19 files, +917 / −281.

## Architecture findings

| # | finding | what landed |
|---|---|---|
| 1 | ureq follows 10 redirects; a 3xx to an unjudged path sidesteps the allow list | `pulsar::worker::agent()` sets `.max_redirects(0)` (the issuer mints over the same agent, so a redirect away from the issuer is not followed either). New test `a_redirect_is_a_status_and_is_never_followed`: a 307 to `/admin/v3/tenants` reaches the user as `307` and the broker is asked exactly once. |
| 2 | `LONGEST_LIFETIME.min(UNKNOWN_LIFETIME)` always 300 | `unwrap_or(UNKNOWN_LIFETIME.as_secs())`; the clamp stays where it belongs, on `expires_in`. |
| 3 | `App::spawners(..)` forwarding constructor used once | dropped; `Spawners { worker, kv, es, pulsar }` is built at its three call sites. |
| 4 | Pulsar leans on ES internals; six es items widened to `pub(crate)` | moved to neutral homes: `engine/http.rs` (`base64`, `percent_decode`, `encode_non_ascii`, `excerpt`) and `model/json.rs` (`flatten`, `JsonKind`, `meta`, `push_cell`). The es items are private again; both engines import the same helpers. `type_name`'s doc now says what it returns: "the type name the grid sorts a column of this kind as". |
| 5 | `req.method != Get` after `check(req)` is unreachable and untested | dropped. `request()`'s doc states the two facts that make it dead: the gate refuses every non-GET before a socket, and `send_once` builds nothing but a GET. The worker-level proof is `a_request_off_the_list_is_refused_and_skips_the_rest` (a `DELETE` script: no byte reaches the broker, the request after it is skipped). |
| 6 | architecture.md lists no Pulsar files or signatures | `.kanban/architecture.md`: module-tree lines for `pulsar/*`, `engine/http.rs`, `model/json.rs`, `tests/live_pulsar.rs`; a `// pulsar/{console,readonly,protocol,token,reply,worker}.rs` signature block next to the Elasticsearch one; the four `ConnConfig` fields; and the v10 row in the schema table. |

## Code-guidelines findings

- **Excerpt written three times** → one `engine::http::excerpt` with `ERROR_EXCERPT`, used by `es/worker.rs`, `pulsar/worker.rs` and `pulsar/token.rs`; the two local constants are gone. Covered by `engine::http::tests::an_error_body_is_cut_on_a_character_boundary`.
- **`authorize`'s unreachable `ok_or_else`** → the header is built from the token just minted; the cached one is taken through a `filter(usable)` on the `Option`.
- **`client_secret: cfg.password.clone()`** — left: `from_conn` takes `&ConnConfig` from the probe, the worker's connect and the profile form, none of which can give the config up.
- **`names.push(name.clone())`** — no action, as the review said.

## Test-coverage findings

1. **mint again after expiry** — `a_token_past_its_lifetime_is_minted_again`: a rotating issuer hands out `tok-1` with `expires_in: 1` and `tok-2` after; the test waits past half the lifetime and shows a second mint, `Bearer tok-1` then `Bearer tok-2` at the broker, and no third mint for the request behind it. `fake_issuer_answering(bodies)` added for that.
2. **`expires_in` branches** — `a_lifetime_is_defaulted_respected_and_clamped`: no `expires_in` (300 s, renews at 240), `99999999999` (clamped to a day, renews at 86 340), `0` (already past, so the next request mints).
3. **`Token`'s `Debug`** — `a_token_prints_stars_and_never_its_value`.
4. **secret/bearer in errors** — `a_failed_connection_never_repeats_the_secret_or_the_bearer`: a 401-twice connect's whole event trace is checked for the secret, its basic-auth base64 and the bearer. The timeout and refusal messages are checked for the secret too.
5. **connect timeout** — `a_broker_that_stays_silent_fails_within_its_timeout`: a listener that accepts and never answers, `test_connect_within(config, 1 s)`, asserting `no answer from 127.0.0.1:<port>` and an elapsed time well under the 30 s default.
6. **traversal and escapes** — `a_dot_segment_is_refused_where_a_star_would_match_it` (`/admin/v2/namespaces/..` is the shape the `*` would otherwise match, plus `%2e%2e`, `%2E%2E`, `.`, and a chained `…%2e%2e/%2e%2e/admin/v3/x`). New gate rule: a path whose escapes change its shape is refused — `a_path_whose_escapes_change_its_shape_is_refused` covers `//`, `%2F` inside a name. Deleting the `..` branch now fails a test.
7. **query keys** — `every_query_key_of_a_request_is_judged`: allowed key + forbidden key in one query, a key with no `=`, a wrong case, an escaped initial letter, and an allowed-on-another-entry key on `/stats`.
8. **duplicate non-GET guard** — removed (see architecture 5).
9. **credentials.json** — `a_paste_that_is_not_a_credentials_json_changes_nothing` (six pastes: no JSON, `[]`, each of the three fields missing, an empty issuer) and `every_shape_of_credentials_json_fills_the_service_account` (camelCase, `token_url` with `/access_token` cut, trailing newline, audience left out). The useless `assert!(…, "{}", form.error.is_some())` is gone.
10. **app wiring** — `src/ui/app/tests/pulsar.rs` now has four tests: scope + client secret from the credential store; `a_pulsar_profile_without_a_service_account_mints_nothing` (None on a machine whose keychain is broken: no prompt, no issuer, no secret on the wire); `a_pulsar_profile_audience_reaches_the_thread`; `disconnect_and_cancel_reach_the_pulsar_thread` (Execute, cancel flag, Disconnect, link gone).
11. **live file** — `only_a_loopback_url_is_accepted` runs without a broker (not `#[ignore]`): loopback accepted, `pulsar.example.test`, `pulsar-proxy.internal.example`, `10.x`, `[fd00::5]` and junk refused; `loopback()` now handles a bracketed IPv6 host. `connect_shows_the_broker_version` asserts a dotted numeric version, not a bare prefix.

## Found while testing

`PulsarConfig::from_conn` kept the issuer, client id and secret of a profile whose authentication is `None` — the thread would mint and hand a bearer to a broker that asked for none. `from_conn` now sends no credentials unless the profile has an authentication (`no_authentication_sends_no_issuer_and_no_credentials`), and the form drops issuer and audience when a broker is switched to `None`.

## Files

New: `src/engine/http.rs`, `src/model/json.rs`.
Changed: `.kanban/architecture.md` · `src/engine/mod.rs` · `src/model/mod.rs` · `src/es/{protocol,readonly,reply,worker}.rs` · `src/pulsar/{protocol,readonly,reply,token,worker}.rs` · `src/ui/app.rs` · `src/ui/app/tests/{mod,pulsar}.rs` · `src/ui/profiles.rs` · `tests/live_pulsar.rs`

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
passes, exit 0: 1790 lib tests (r1: 1770), 0 failed.

Live, against the local containers:

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
PULSAR_TEST_URL=http://127.0.0.1:18080 \
cargo test --test live --test live_redis --test live_es --test live_pulsar -- --ignored --test-threads=1
```
`live` 108 ok · `live_redis` 19 ok · `live_es` 31 ok (they cover the moved helpers against a real cluster) · `live_pulsar` 7 ok.

`--test uat -- --ignored --test-threads=1`: 10 ok, the same three `sql::` tests fail as on the base commit `b5bf37f` (`No nodes found matching the query: demo_shop`, verified identical in r1); not caused by this card.

## Left open

- **Topic tree**: `Tree::Topics` still draws and asks nothing — the tenant/namespace/topic browsing is the next Pulsar card. The gate already allows every call it will make.
- **Diagnostics**: no bundled Pulsar diagnostic ships; `diag` knows the `pulsar` extension and `#` comments.
- **Token against a real issuer**: the standalone broker has no OAuth issuer, so `a_service_account_mints_at_the_issuer_and_gets_in` skips unless `PULSAR_TEST_ISSUER`/`_CLIENT_ID`/`_CLIENT_SECRET` name a loopback issuer. Minting, caching, expiry, 401-retry and the no-leak rules are unit-tested against a fake issuer.
- **Typed secret → credential store on save**: covered engine-agnostically (`app.save(profile, Some(password))` and `connecting_a_saved_profile_takes_its_password_from_the_keychain`); a Pulsar copy would be a second test for the same bug.
- **Two new shared modules** (`engine/http.rs`, `model/json.rs`) are outside the card's boundary list — the architecture review's finding 4 asked for a neutral home for helpers two engines share; both are recorded in architecture.md's module tree.

KANBAN-DONE Y-33
