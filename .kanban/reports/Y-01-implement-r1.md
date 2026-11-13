# Y-01 implement r1

## Changed
- `src/store/profiles.rs`: `enum Auth { None, Password }` (`label`/`parse`), `Profile.auth`, column in SELECT/INSERT/UPDATE.
- `src/store/db.rs`: migration 7 (`auth TEXT NOT NULL DEFAULT 'password'`); version asserts 7; test `a_version_six_file_keeps_its_profiles_on_password_auth`.
- `src/ui/profiles.rs`: "Authentication" combo (ES: None / Basic (user + password) / API key; Redis: None / Password; SQL Server: none shown). None hides user + password and clears them on save. API key = empty user + password. A bare `http(s)://` host in a new ES/Redis form starts on None. Tests: `choosing_none_hides_user_and_password_and_saves_no_credentials`, `a_new_form_with_a_bare_url_starts_on_none`.
- `src/ui/app/connection.rs`: `open_connection` skips keychain and prompt for `Auth::None` (empty user and password); `save` deletes any stored password for `Auth::None`, ignoring errors.
- `src/ui/app/tests/es.rs`: `an_es_profile_without_auth_connects_without_touching_the_keychain` (keychain fn errors for the id; no prompt, no error, no auth header).
- `tests/live_es.rs`: `a_profile_without_credentials_lists_indices_or_is_refused_as_unauthenticated`.
- `auth: Auth::Password` added to all other `Profile` literals (src, tests/uat, examples/perf_frames.rs).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` -> all green (lib 1471 passed). Built with `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0` because the disk was nearly full.

## Open
- Live ES test not run: no Elasticsearch listens on 127.0.0.1:19200 here (connection refused). It compiles and is `#[ignore]`.

KANBAN-DONE Y-01
