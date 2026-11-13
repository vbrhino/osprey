# Y-01 implement r3 (review round 2 rework)

Commit `0ab7ea6`.

## Changed
- `src/ui/profiles.rs`:
  - `fn is_api_key(&self)` replaces the three repeated `kind == Elastic && api_key` checks.
  - The second `impl ProfileForm` block is merged into the first.
  - Tests:
    - `choosing_none_…` now types a password before choosing None and asserts that it is dropped.
    - `a_new_form_with_a_bare_url_starts_on_none` covers a bare URL, a URL with userinfo and a plain host.
    - New tests: `a_bare_url_leaves_a_saved_profile_and_a_picked_choice_alone`, `choosing_an_api_key_hides_the_user_and_saves_none`, `a_saved_profile_without_a_user_opens_on_its_api_key`, `a_sql_server_form_has_no_authentication_choice_and_saves_a_password`.
    - Helpers: `type_host`, `search`, `new_search`.
- `src/store/profiles.rs`: `Auth::parse` uses `match`. Test `an_unknown_auth_reads_as_a_password`.
- `src/ui/app/tests/es.rs`: the `Auth::None` connect test also holds a session password. Its `cfg.auth == None` assertion pins that the None guard runs before the session-password arm.
- `src/ui/app/tests/redis.rs`: `a_redis_profile_without_auth_connects_without_a_user_or_the_keychain` (broken keychain, seeded user; Connect has an empty user and password).
- `src/ui/app/tests/connection.rs`:
  - `saving_a_profile_without_auth_forgets_its_password`: removes the stale keychain entry and the session password.
  - `saving_a_profile_without_auth_ignores_a_broken_keychain`: shows no error.
- Mutation check: removing `self.password.clear()` on Save and removing the `auth_picked` guard each make a new test fail.

## Verification
`CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → exit 0; lib 1479 passed, 0 failed. Log: `.kanban-out/Y-01-verify.log`.

## Left open (deliberate)
- API-key choice, bare-URL → None guess and `auth_picked` stay. The brief requires them (architecture review suggested dropping them). They are now tested.
- On save, `Auth::None` still deletes the stored password, because the brief says "saving clears any stored password". The error is ignored.
- `open_connection` gets no `Kind::Mssql` guard. Only a hand-edited store can hold Mssql + `auth='none'`, and the form forces Password.
- The live ES test was not run: nothing listens on 127.0.0.1:19200. It still builds `EsConfig` directly, which the AC allows.

KANBAN-DONE Y-01
