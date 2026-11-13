# Y-01 review: test-coverage, round 2

`cargo test -q` passes (1479 lib tests plus integration tests). Round-1 findings, judged against commit 0ab7ea6:

- Typed password in the None form test: fixed. `type_in` types "secret" before None is picked; the test asserts `password == None`.
- Redis connect with None: fixed. `a_redis_profile_without_auth_connects_without_a_user_or_the_keychain` uses a broken keychain and a seeded `cfg.user`, and asserts an empty user and password in `KvCommand::Connect`.
- Save branch for `Auth::None`: fixed. Two tests in `tests/connection.rs`:
  - the keychain entry and the session password are gone after the save;
  - a broken keychain leaves `profile_error` empty.
- Guard ordering against `session_passwords`: fixed. The ES test now seeds a session password before connect.
- `guess_auth_from_host`: fixed. A table test covers a bare URL (None), userinfo (Password) and a plain host (Password). A second test covers a saved profile and a picked choice.
- API-key mode: fixed. Tests cover the hidden User and Password fields, a saved empty user with the key as password, and a stored profile without a user opening as API key.
- SQL Server form: fixed. A test checks that there is no Authentication row and that Save forces `Auth::Password`.
- `Auth::parse` fallback: fixed. A raw `auth = 'kerberos'` update reads back as `Password`.
- Live ES test: unchanged. It was already acceptable per the AC wording and I raised no defect.

No new defects introduced by the fixes.

VERDICT: accept

KANBAN-DONE Y-01
