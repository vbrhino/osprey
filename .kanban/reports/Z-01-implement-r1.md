# Z-01 — implement report (round 1)

Branch `Z-01`, worktree `/Users/rhino/Work/.worktrees/mssql-ui/Z-01`. Four commits, nothing pushed.

```
95ed736 Z-01: a SQL Server profile that arrives on None opens on a SQL login
eb15f86 Z-01: store, file and form tests for the Windows authentication
edb188e Z-01: Auth::Windows on ConnConfig, NTLM in to_tiberius, the form's Authentication choice for SQL Server
e2837b9 Z-01: tiberius features sspi-rs and winauth, vendored sspi 0.23
```

## What changed

**Dependencies**

- `Cargo.toml` — tiberius features now `tds80, rustls, chrono, rust_decimal, sspi-rs, winauth`.
- `vendor/tiberius/Cargo.toml` — `[target."cfg(unix)".dependencies.sspi] 0.18 → 0.23` (the only vendor
  edit). `Cargo.lock` regenerated: `sspi 0.23.1`, one `crypto-common 0.2.2`, the vault's
  `chacha20poly1305 0.11.0` unchanged.
- `scripts/tiberius-patch.sh` — **not changed**: the script keeps no patch list, it diffs
  `vendor/tiberius` against pristine 0.13.0, so the sspi line rides along. `tiberius-patch.sh check`
  passes: `ok: apply on pristine reproduces vendor/tiberius`.

**Model** (`src/store/profiles.rs`, `src/conn/config.rs`)

- `Auth::Windows` added, label `windows`, `Auth::parse` reads it; unknown labels still read `Password`.
  No migration: the `auth` column is TEXT.
- `auth` **moved from `Profile` to `ConnConfig`** (`pub auth: Auth`, doc as in architecture.md). The
  architecture gives the field to `ConnConfig`; keeping it on both would put the same fact in two
  structs, and `to_tiberius` — which is what has to get it right — only sees `ConnConfig`. So
  `Profile.auth` is gone and every site reads `profile.cfg.auth`; the store reads/writes the `auth`
  column through `cfg.auth`.
- `to_tiberius` picks `AuthMethod::windows(&user, &password)` for `Windows`, `sql_server` otherwise;
  the user goes in as typed (`DOMAIN\user`), tiberius splits the domain.
- `ConnConfig`'s hand-written `Debug` gained `auth` and still prints `password: "***"`.

**Every "has a password" site** — all of them already keyed on `!= Auth::None`, so `Windows` behaves
like `Password` with no further change: keychain read and password prompt
(`src/ui/app/connection.rs:179,202,454,589`), the vault sweep (`src/ui/app/passwords.rs:535`),
export sealing (`src/ui/app/transfer.rs:162,199`, was `== Auth::Password`, now `!= Auth::None`),
import's `PasswordChange` (`src/store/transfer.rs:322`), and `same_server` compares `cfg.auth` so a
profile moved from a SQL login to NTLM does not keep the old stored password.

**Profile form** (`src/ui/profiles.rs`)

- The Authentication combo is drawn for every kind. SQL Server offers `SQL Server login` /
  `Windows (NTLM)`; Redis keeps `None`/`Password`, Elasticsearch `None`/`Basic`/`API key`.
- Windows keeps User and Password visible; the User field is hinted `DOMAIN\user`.
- Switching kind: away from SQL Server resets `Windows → Password`; onto SQL Server resets
  `None → Password` (SQL Server has no login-less authentication).
- `ProfileForm::new` opens a SQL Server profile that arrives on `None` (older file, import) on
  `Password` — the guarantee the old "SQL Server has no auth choice" test carried.

**Retry rule — checked, no code change needed.** Nothing in the app re-logs-in after a *login*
failure, for any auth:

- `src/db/worker.rs`: a failed `Command::Connect` leaves `Slot::Closed` and keeps no config;
  `revive` only reopens `Slot::Lost`, which only a socket that broke **after** a successful login
  produces. `Command::Health` on a closed slot answers `not connected` without dialling.
- `src/ui/app/health.rs` / `src/ui/health_widget.rs`: health is only polled for links that reported a
  server (`session.server.is_some()`); the widget has no buttons. `connect_failed` closes the link,
  so a refused profile is never polled.
- The only paths that dial are clicks: the tree's Connect, the form's Test connection, the password
  prompt, and `open_for_run` (running a query).

## Tests

- `src/conn/config.rs` — `to_tiberius_logs_in_with_ntlm_for_a_windows_profile`: the Config's auth
  equals `AuthMethod::windows(r"ACME\ada", pw)` as tiberius renders it (domain split off, user `ada`).
  The SQL-login half is already pinned by `to_tiberius_applies_every_setting_the_config_asks_for`
  (`auth: SqlServer(...)`), so no second test for it. The exact-`Debug` test now lists `auth`.
- `src/store/profiles.rs` — `a_windows_profile_reads_back_as_windows` (label written and parsed,
  `ACME\ada` intact); the existing `an_unknown_auth_reads_as_a_password` and the v6-migration test in
  `src/store/db.rs` still cover "old rows read password".
- `src/store/transfer.rs` — `a_windows_profile_keeps_its_authentication_through_a_file`.
- `src/ui/profiles.rs` (kittest) — `a_sql_server_form_offers_windows_and_saves_it` (combo reads
  `SQL Server login`, picking Windows draws the `DOMAIN\user` hint and keeps the Password field,
  Save gives `Auth::Windows`); `redis_and_elasticsearch_forms_do_not_offer_windows`;
  `switching_kind_moves_the_authentication_with_it`;
  `a_sql_server_profile_on_none_opens_on_a_password`.
- `tests/live.rs` — `a_windows_login_is_offered_once_and_the_server_refuses_it`: a Windows profile
  `OSPREY\nobody` behind a connection-counting proxy; the worker answers `ConnectFailed` with the
  server's own words, the password is not in them, no second event within 500 ms, and exactly one
  TCP connection. Observed message:
  `Token error: 'Login failed. The login is from an untrusted domain and cannot be used with
  Integrated authentication.' on server 3f8c564d71ed … (code: 18452, state: 1, class: 14)`.

Files outside the brief's boundary, touched only because `auth` moved into `ConnConfig`:
`src/store/db.rs`, `src/ui/conn_tree.rs`, `src/ui/connect.rs`, `src/kv/protocol.rs`,
`src/ui/app/tests/{mod,connection,es,redis,profile_tls,test_connection}.rs`,
`tests/uat/{sql,es,redis}.rs`, `examples/perf_frames.rs` — fixtures and one assertion, no behaviour.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -q -- -D warnings && cargo test -q
```
all clean: 1636 lib tests, plus 3 + 3 + 2 + 7 + 16 in the other targets, 0 failed. The release-only
sort perf test did **not** fail in this debug run.

```
MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' \
REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' \
ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!' \
cargo test --test live -- --ignored --test-threads=1
```
`107 passed; 0 failed` (96.9 s), including the new Windows test. Also ran
`--test live_redis` (31 passed) and `--test live_es` (19 passed). `cargo test --test uat` was not
run: it needs the seeded `demo_shop` fixtures, and its fixtures only changed with the field move.

## Left open

- Nothing pushed; no PR.
- Kerberos / single sign-on stays out of scope, as on the card: `AuthMethod::Integrated` is not used.
- `Auth` is defined in `store::profiles` and imported by `conn::config` (as architecture.md draws
  it); that is a module cycle inside the crate, worth a look if the architecture seat prefers `Auth`
  next to `Kind` in `engine`.
- The Windows login was only ever tried against the local container, which has no domain; the real
  domain round-trip is the owner's first click on the laptop.

KANBAN-DONE Z-01
