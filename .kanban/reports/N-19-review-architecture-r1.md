# N-19 review — architecture (r1)

Scope check: `git diff build...HEAD` touches only `src/ui/app.rs` and `src/ui/connect.rs`, as `architecture.md` assigns. No `Cargo.toml`, `lib.rs` or `mod.rs` changes. `ConnectForm` is gone; `connect::validate` and its tests stay, and `ui/profiles.rs` still uses `validate`. `App::new(cc)` and `eframe::App` match the fixed interface; `with_worker` is private. Threading holds: store and keychain calls run on the UI thread only on discrete actions (connect, save, delete, run), events drain via `try_recv`, the DB thread owns the client, channels are `std::sync::mpsc`, and no shared state was added. Nothing is over-engineered. `cargo fmt --check`, `clippy -D warnings` and `cargo test -q` pass (209 passed).

## Findings

- `src/ui/app.rs:332-339` with `:166-169` and `:187`: in-memory store ids collide with keychain accounts.
  - What happens: when `open_default` fails, the app falls back to an in-memory store, and that store numbers profiles from 1 again. `Save` then calls `secrets::set_password(id, …)` and `Delete` calls `secrets::delete_password(id)` on the account `profile-<id>`, which belongs to the profile with that id in the real on-disk store.
  - Why it matters: the architecture keys keychain entries by the store id, so the id has to be stable across runs. A user who saves one profile while the store is broken overwrites the keychain password of on-disk profile 1, and a delete removes it. The next normal start then connects that profile with the wrong password, or none.
  - Fix: skip keychain writes and deletes, or refuse saves with a password, while `store_error` says the store is not the file on disk.
  - Severity: the AC requires the fallback and the keychain write, so this follows the card; it is a should-fix, not a block.
- `src/ui/app.rs:116` and `:33`: `record` puts history write failures in `store_error`.
  - What happens: `store_error` is documented as "why the store is not the file on disk". A failed `record_query` overwrites that reason, the value is never cleared, and `save`/`delete` (`:156`, `:179`) reuse it as their error text.
  - Why it matters: one field now holds two different states. If the field also gates keychain writes (the fix above), a transient history error would block keychain writes for the rest of the session.
  - Fix: keep a separate status for history write failures.
  - Severity: minor.
- `src/ui/app.rs:743-745` (`on_exit_ends_the_db_thread`): the test now opens the real store.
  - What happens: the test calls `App::new`, which now runs `Store::open_default()`.
  - Why it matters: `cargo test` creates or migrates the developer's real `<data dir>/mssql-ui/store.sqlite3`. Unit tests should not depend on the host's data dir, and a test run should not change it.
  - Fix: build the app with `with_worker(worker::spawn(..), Store::open_in_memory().ok(), None)` and keep `App::new` out of the test, or accept the side effect knowingly.
  - Severity: minor.

VERDICT: accept

KANBAN-DONE N-19
