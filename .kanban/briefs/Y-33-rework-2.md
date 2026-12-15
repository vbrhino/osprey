# Y-33 — Pulsar engine: profile, token, worker, read-only gate

You implement card Y-33 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-33-*.md`. Nothing else on the
board concerns you.

## Goal
Owner chose the service-account route for Pulsar. Analysis: `~/Agent/ce/mssql-ui/pulsar-analysis.md` (read §1–§6;
its call list §4 is the allow list, its seam table §6 is the plan). Build the engine core: profile, token, worker,
gate, connect.

## Constraints
- Admin REST v2 over the pinned `ureq` (as `src/es/worker.rs`), no `pulsar` crate, no `oauth2` crate. Token POST
  by hand with ureq.
- Read-only is the app's guarantee: the gate (`pulsar::readonly::check`) runs in the worker on every request,
  including the fixed requests the UI builds; plus a method check (GET only). No override in v1.
- Mirror the ES engine layout (`src/es/{protocol,worker,readonly,reply}.rs`) as `src/pulsar/`.
- The profile form shows for Pulsar: URL, Tenant (optional), Namespace (optional), Authentication `None` /
  `Service account` (Issuer URL, Client ID, Client secret, Audience) and a `Paste credentials.json` button.
- Plain `http://` is allowed (the CE proxy is HTTP today) but the form shows a weak warning "the token travels
  unencrypted" for an http URL with a service account.

- Local test broker: `apachepulsar/pulsar:4.0.4` standalone, container `mssql-ui-pulsar`, admin
  `http://127.0.0.1:18080` (no auth). Live tests in `tests/live_pulsar.rs`, `#[ignore]`, env
  `PULSAR_TEST_URL=http://127.0.0.1:18080`; they refuse any URL whose host is not loopback. Never contact an
  `*.example.test` host.

## Boundaries
New `src/pulsar/`, `src/engine/mod.rs`, `src/store/profiles.rs`, `src/store/transfer.rs`, `src/conn/config.rs` (if the
config lives there), `src/ui/profiles.rs`, `src/ui/link.rs`, `src/ui/icons.rs`, the compiler-listed match sites,
`tests/live_pulsar.rs`, and tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Y-33 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green. No `Cargo.toml` change. `lib.rs` only gains `pub mod pulsar`. Threading holds: own worker thread, `std::sync::mpsc`, `Handle<PulsarCommand>`, UI never blocks. Allow list, token and worker follow the analysis §4/§6.

## Findings

1. src/pulsar/worker.rs:147 — `agent()` leaves ureq's default redirect following (10 hops) on. The gate judges only the request path; a 3xx from the broker or proxy to another path is followed and never re-checked, so the "fails closed" allow list (peek, `?getPreciseBacklog`, `/admin/v3`) can be sidestepped by a redirect. Set `.max_redirects(0)` on the broker agent; a 3xx then reports as a status.
2. src/pulsar/token.rs:~86 — `LONGEST_LIFETIME.as_secs().min(UNKNOWN_LIFETIME.as_secs())` is an obscure way to write `UNKNOWN_LIFETIME.as_secs()` (always 300). Misleads the reader about which constant rules. Use the one constant.
3. src/ui/app.rs:415 — `App::spawners(..)` is a forwarding constructor for the `Spawners` struct, used once; the literal at line 401 builds the same struct inline. Extra indirection nobody needs; build `Spawners { .. }` at the call site and drop the fn.
4. src/pulsar/{reply,token,worker,readonly}.rs — Pulsar imports helpers from the Elasticsearch engine (`es::protocol::base64`, `es::readonly::percent_decode`, `es::worker::encode_non_ascii`, `es::reply::{JsonKind, flatten, meta, push_cell}`), and six es items were widened to `pub(crate)`. One engine now depends on another's internals; a later ES change can break Pulsar. Reuse is right (no duplicate code), but the home is wrong — low priority: move them to a neutral module in a follow-up, or accept and note it in architecture.md. Also es/reply.rs `type_name` doc was reworded to "server type name" while it still returns Elasticsearch names (`long`, `keyword`).
5. src/pulsar/worker.rs:255 — the `req.method != Method::Get` branch after `check(req)` is unreachable (`check` already refuses every non-GET) and untested. Intended as the second net; either keep it and test it by calling `request` with a POST, or drop it. (Check the card's "worker refuses every non-GET before any socket" is covered by a test on `request`.)
6. .kanban/architecture.md — the Pulsar section lists no files or public signatures (the Elasticsearch section does at ~224 and ~1119–1160), so "implements the exact signatures listed there" cannot be checked. `src/pulsar/{token,reply,console}.rs` and `ConnConfig`'s four new Pulsar fields (`tenant`, `namespace`, `issuer_url`, `audience`) are undocumented there. Card gap, not a code defect.

## Not findings
- `Box<ConnConfig>` in `db/worker.rs` and the `perf_frames.rs` spawner are forced by the bigger `ConnConfig` / new spawner; clippy-driven, fine.




### test-coverage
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



Rework reasons: findings 1, 3 and 5 are criteria written into the card ("mints again after expiry", "Debug `***`", "within the connect timeout") with no failing test. Finding 6 weakens the proof for the read-only gate's `..` handling.


