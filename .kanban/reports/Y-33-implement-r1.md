# Y-33 — implement r1

## What landed

**Engine core** — `src/pulsar/` mirroring `src/es/`:

| file | what |
|---|---|
| `protocol.rs` | `PulsarConfig` (base URL from URL-or-host+port+encrypt, tenant, namespace, issuer, client id/secret, audience default `pulsar`), `PulsarRequest`, `PulsarCommand`. Hand-written `Debug`: `client_secret: "***"`. |
| `console.rs` | one `METHOD path` per line, `#`/`//` comments, no bodies (a body line names its line). |
| `readonly.rs` | the gate: allow list = analysis §4 (all 15 calls), GET only, per-entry query keys, percent-decoded path and keys, `.`/`..` and wildcards refused, fails closed. |
| `token.rs` | `POST <issuer>/access_token`, form `grant_type=client_credentials&audience=…`, client id/secret as basic auth; cached, renewed at half lifetime and `RENEW_BEFORE` 60 s; unknown lifetime 300 s, longest honoured 86 400 s; error quotes the issuer body, never the secret. |
| `reply.rs` | broker JSON → grids: array of objects = one row per object, list of names = one `value` column, object = `path`/`value` leaves, bare value = one cell. |
| `worker.rs` | connect banner `Pulsar <version>` from `/admin/v2/brokers/version`; gate + method check in `request()` for **every** request including the fixed connect one; 401 → one fresh mint and retry, second 401 fails the query; 30 s timeout, 64 MiB body limit. |

**Profile** — `ConnConfig` gains `tenant`, `namespace`, `issuer_url`, `audience` (client id = `user`, client secret = `password`, so it lives in the credential store). Store migration 10 adds the four columns; `profiles.rs` and `transfer.rs` carry them (older export files still import).

**Form** (`src/ui/profiles.rs`) — Admin URL, Tenant (optional), Namespace (optional), Authentication `None` / `Service account` → Issuer URL, Client ID, Client secret, Audience, and `Paste credentials.json` (accepts `issuer_url`/`issuerUrl`, `client_id`/`clientId`, `client_secret`/`clientSecret`/`secret`, optional `audience`, or a `token_url` whose `/access_token` is cut off). The pasted secret goes to the typed-password field → credential store, never the row. An http URL with a service account shows `the token travels unencrypted`. A service account without issuer or client id is not saved.

**Wiring** — `Kind::Pulsar` (label `pulsar`, display `Pulsar`, port 8080, `TreeKind::Topics`, caps), `icons::BROADCAST`, `Backend::Pulsar(PulsarHandle)`, `spawn_pulsar` in `App`, probe `test_connect`, no write override: the editor-bar override checkbox is hidden for a Pulsar connection.

## Files

`src/pulsar/{mod,protocol,console,readonly,token,reply,worker}.rs` (new) · `src/lib.rs` · `src/engine/mod.rs` · `src/conn/config.rs` · `src/conn/probe.rs` · `src/store/{db,profiles,transfer}.rs` · `src/ui/{profiles,link,icons,tree,editor,view,conn_tree,run_gate}.rs` · `src/ui/app.rs` · `src/ui/app/{connection,passwords,view}.rs` · `src/ui/app/tests/{mod,pulsar,es,redis,profile_tls,test_connection}.rs` · `src/db/worker.rs` · `src/diag/mod.rs` · `src/es/{protocol,readonly,reply,worker}.rs` (helpers made `pub(crate)` for reuse: `base64`, `percent_decode`, `encode_non_ascii`, `flatten`/`meta`/`push_cell`/`JsonKind`) · `examples/perf_frames.rs` · `tests/live_pulsar.rs` (new) · `tests/uat/support.rs`

39 files, +3421 / −106, four commits on `Y-33`.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
passes: 1770 lib tests, plus the doc/integration suites, 0 failed. New tests: 38 `pulsar::`/engine ones, 6 profile-form ones, 3 store ones (migration 10, profile round-trip, export/import), 1 app wiring one.

Live suites (local containers `mssql-ui-test`, `mssql-ui-redis`, `mssql-ui-es`, `mssql-ui-pulsar`):

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
PULSAR_TEST_URL=http://127.0.0.1:18080 \
cargo test --test live --test live_redis --test live_es --test live_pulsar -- --ignored --test-threads=1
```
`live` 108 ok · `live_redis` 19 ok · `live_es` 31 ok · `live_pulsar` 7 ok (connect banner, tenants/namespaces, topic list + partitions + stats + subscriptions of a scratch topic it creates and deletes, a write refused with the broker's permissions unchanged, everything off the list refused, probe version).

`--test uat -- --ignored --test-threads=1`: 10 ok, 3 fail — `sql::browsing_a_table_shows_its_first_thousand_rows`, `sql::filtering_orders_of_one_customer`, `sql::sorting_orders_newest_first`, all `No nodes found matching the query: demo_shop`. The same three fail identically on the base commit `b5bf37f`; not caused by this card.

## Left open

- **Topic tree**: `Tree::Topics` exists and asks nothing — a Pulsar connection's tree panel is empty until the card that builds tenant/namespace/topic browsing. The gate already allows every call that tree will make.
- **Diagnostics**: `diag` knows the `pulsar` extension and `#` comments but ships no bundled Pulsar diagnostic.
- **Token against a real issuer**: the standalone broker has no OAuth issuer, so `a_service_account_mints_at_the_issuer_and_gets_in` skips unless `PULSAR_TEST_ISSUER`/`_CLIENT_ID`/`_CLIENT_SECRET` name a loopback issuer. Minting, caching, renewal, 401-retry and the secret-never-leaks rules are covered by unit tests against a fake issuer.
- **Clippy fallout of the wider `ConnConfig`** (+96 bytes): three profile-carrying enums now box their payload — `FormAction::Save`, `AfterUnlock::Connect`, `db::worker::Slot::Lost`. Behaviour-neutral; the first two are in this card's files, `Slot::Lost` only because the SQL worker holds a `ConnConfig`.

KANBAN-DONE Y-33
