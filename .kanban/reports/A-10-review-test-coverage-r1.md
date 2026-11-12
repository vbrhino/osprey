# A-10 review: test-coverage (r1)

Ran `cargo test -q`: no failures. Both ACs have a test that fails if the behaviour breaks.

- AC1 (`http://u:p@h:9200` → host `http://h:9200`, user `u`, password): `src/ui/profiles.rs:929` asserts host, user and the password in `FormAction::Save`. The password goes to the keychain through the `Save` action, as before.
- AC2 (server_name has no `@`): `src/es/protocol.rs:192` asserts `EsConfig::from_conn(..).base_url`. `src/es/worker.rs:144` sets `server_name` from `base_url`, so this covers it indirectly. No test builds the `DbKey` itself.

Findings (none block the ACs):

- src/ui/profiles.rs:929 — `split_userinfo` has one test, covering `user:pass` with no path, no uppercase scheme and a typed user field that was empty. A regression in any of these would not fail:
  - `user@host` with no password: `secret` is `None` and the password typed in the form must survive. Dropping the `if let Some(secret)` guard would wipe it.
  - Userinfo password versus a password already typed in the form: which one wins is untested.
  - A `@` in the password (`rsplit_once`): `u:p@ss@h` must give password `p@ss`. Switching to `split_once` would leak part of the password into the host.
  - A path after the host (`http://u:p@h:9200/es/`): the path must be kept.
  - `HTTP://` and `https://`: the scheme match is case-insensitive.
  - Surrounding whitespace in the host.
  - Add a small table-driven unit test on `split_userinfo` for these.
- src/ui/profiles.rs:225 — `kind == Kind::Elastic` is untested. A SQL Server host that contains `@`, or any non-Elastic profile, must pass through unchanged. Removing the kind guard would not fail any test. Add one case with a non-Elastic kind and a host with `@`.
- src/es/protocol.rs:192 — `without_userinfo` is tested only with `user:pass@` plus a path. Missing: `@` in the password (`rsplit_once`), `user@` with no password, and an `@` in the path or query (for example `http://h:9200/a@b`), where it must not be stripped because the `rest.find('/')` boundary protects it. A path `@` bug would not fail anything. Add 2–3 asserts to the existing test or a sibling.
- src/es/protocol.rs:192 — `base_url` is the only thing asserted. AC2 names the DbKey. If someone changes `worker.rs:144` to use another field, no test fails. Optional: assert the `DbKey.server_name` in a worker test with a userinfo host (`src/es/worker.rs` tests around lines 627 and 753 build configs).

VERDICT: rework

KANBAN-DONE A-10
