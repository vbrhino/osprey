# N-19 — implement report (r1)

## Changed files (commit `e23fdf2`, branch `kanban/N-19`)

- `src/ui/app.rs` — store, profile manager, keychain, environment bar, history recording, tests.
- `src/ui/connect.rs` — `ConnectForm` removed (with `FIELD_WIDTH`, `database_from` and the form's tests);
  `validate` and its tests kept; module doc now describes what is left.

## app.rs

| item | what it does |
|---|---|
| `App` fields | `store`, `store_error`, `profiles: ProfileManager`, `connected: Option<Profile>` (password cleared) added; worker, session, editor, grid code unchanged |
| `open_store()` | `Store::open_default()`, on failure `Store::open_in_memory()` + `history and profiles are not saved: <error>` |
| `with_worker(worker, store, store_error)` | test seam; reads the profiles once at startup |
| `show_connections` | the `Connections` window over `ProfileManager`, only while `session.server` is `None` |
| `apply_action` | routes `Connect` / `Save` / `Delete` |
| `connect` | `secrets::password(id)` (`None` id → empty password, no keychain call — commented in code), keychain error → `set_error`, nothing sent; otherwise `Command::Connect(cfg)` with the profile's `cfg` incl. `read_only`, and `connected` kept with an empty password |
| `save` | `save_profile` → `set_password` when `Some` → `reload_profiles`; either failure via `set_error` |
| `delete` | `delete_profile` → `reload_profiles` → `delete_password`; failures via `set_error` |
| `show_connection` | bar filled with `environment_color` of `connected`: `folder / name · env`, `READ ONLY` when `cfg.read_only`, server line, `Disconnect`; text colour picked from `Color32::intensity` so prod red stays readable |
| `run` → `record` | `record_query(session.context, sql, now_ms())` before `Command::Execute`; no context → not recorded |
| `drain_events` | `ConnectFailed` → `set_error` + `connected = None`; `Connected` → `set_error(None)`; `Disconnected` → both |
| `show_status` | `store_error` in red above the query status |
| `now_ms()` | one private fn over `SystemTime::now()` |

Store and keychain calls happen at startup, on a manager action, or on a run — never per frame.

## Deliberate deviation — `store: Option<Store>`, not `store: Store`

The brief fixes `store: Store`, but `Store::open_in_memory()` is fallible too and `App::new` returns
`Self` (architecture.md), so a branch exists where no `Store` value can be built. The card's standards
forbid `unwrap()`/`expect()` outside tests, and a startup panic would kill the window the AC asks for.
So the field is `Option<Store>`: `open_store()` returns `(Option<Store>, Option<String>)`, and `save`,
`delete` and `record` guard on it (`save`/`delete` show `store_error` in the manager, `record` does
nothing — the status line already says nothing is saved). Say the word and `store: Store` + a panic in
that one branch is a five-line change.

## Tests (`src/ui/app::tests`, 14; 7 new)

New tests, each verified by mutation — the new test fails on exactly the bug it names:

| test | bug | mutation → result |
|---|---|---|
| `a_run_records_the_query_for_its_database` | a run that streams rows but never files the sql | `self.record(&sql)` dropped → FAILED |
| `a_run_without_a_context_records_nothing` | a query before the context is known filed under an empty key | `context.unwrap_or_else(empty DbKey)` → FAILED (counts `history` rows through `Store::conn`) |
| `connecting_a_profile_sends_its_configuration_and_keeps_no_password` | `read_only` dropped on the way to the worker; password kept in `connected` | `cfg.read_only = false` → FAILED; `connected.cfg.password.clear()` dropped → FAILED |
| `a_connect_failure_shows_in_the_manager_and_a_connect_clears_it` | the failure never reaches the manager; an open connection keeps the old one | `set_error(Some(message))` dropped → FAILED; `Connected => set_error(None)` dropped → FAILED |
| `the_bar_names_the_connected_profile_and_its_read_only_state` | the bar shows only the server line | profile/`READ ONLY` labels dropped → FAILED |
| `saving_a_profile_writes_its_row_to_the_store` | Save closes the form and writes nothing | `save_profile` skipped → FAILED |
| `deleting_a_profile_removes_its_row_from_the_store` | Delete leaves the row behind | `delete_profile` skipped → FAILED |

The Connect test uses a profile with `id: None`, which skips the keychain and connects with an empty
password — said in a comment above the fixture. No test writes to the keychain (the `Save` tests pass
`password: None`); `deleting_a_profile_removes_its_row_from_the_store` only attempts a keychain delete
of an entry that was never written, and asserts on the store rows, so a keychain failure there cannot
make it red.

Drawing helpers: `drawn` runs two headless frames (a window lays out its contents on the frame after
the one that opened it) and returns the galley texts, so the manager and bar tests assert what the user
is shown without touching private fields.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: `cargo fmt --check` clean, clippy `Finished dev profile` with no warnings,
`cargo test -q` → **209 passed, 0 failed, 3 ignored** (lib+doc), 22 ignored (`tests/live.rs`), 2 passed
(example). `cargo test --lib ui::app` → 14 passed, identical over three consecutive runs.
No server was contacted; the only port in the tests is `example.test:1433` on test channels.

## Left open

- AC1's message is not covered by a test: `open_store()` is private and `App::new` opens the real
  store of this machine (the `on_exit_ends_the_db_thread` test runs that path, so startup is exercised,
  just not asserted).
- The keychain error paths (`password` failing on Connect, `set_password`/`delete_password` failing)
  cannot be forced from a test without writing to this machine's keychain; they are wired and reviewed
  by eye only.
- `profile_label` and `bar_text` are private and only asserted through the drawn bar (the exact
  `folder / name · env` string is pinned; the contrast rule is not).
- Explorer and history panel (N-20) are not wired: `store` is read for profiles and written on runs,
  nothing reads `history` or `favorite_tables` yet.

KANBAN-DONE N-19
