# N-01 — implement report (r1)

Branch `kanban/N-01`, commit `5f706fa` — "N-01: Pin keyring, rusqlite, directories; create the new module files". Not pushed.

## Changed files

| File | Change |
|---|---|
| `Cargo.toml` | three lines appended to `[dependencies]`, verbatim: `keyring = "=4.2.0"`, `rusqlite = { version = "=0.41.1", features = ["bundled"] }`, `directories = "=6.0.0"` — nothing else touched |
| `Cargo.lock` | resolved transitive deps of the three crates (+826 lines, cargo-generated) |
| `src/lib.rs` | `+ pub mod store;` |
| `src/sql/mod.rs` | `+ pub mod lex; pub mod readonly;` |
| `src/db/mod.rs` | `+ pub mod catalog;` |
| `src/ui/mod.rs` | `+ pub mod profiles; pub mod explorer; pub mod history;` |
| `src/store/mod.rs` | new: `//!` line + `pub mod db; profiles; secrets; history; favorites;` |
| `src/sql/lex.rs`, `src/sql/readonly.rs`, `src/db/catalog.rs`, `src/store/{db,profiles,secrets,history,favorites}.rs`, `src/ui/{profiles,explorer,history}.rs` | new, one `//!` line each, no logic |

Every file of the module tree in `architecture.md` now exists and is declared. No existing module file changed beyond `mod` lines; no logic, no public items added.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green (`~/.cargo/bin/cargo`, cargo 1.99.1, macOS):

- `cargo build` — `Finished dev profile … in 7.17s`
- `cargo clippy --all-targets -- -D warnings` — exit 0, no warnings (empty modules are clean)
- `cargo test -q` — 88 passed, 0 failed, 2 ignored (unit) + 6 ignored (`tests/live.rs`) + 2 passed (example tests)
- `cargo fmt --check` — clean

No server connection was made; port 1433 untouched.

## Open points

- **Mod order**: the brief asks for the declaration order of `architecture.md`'s module tree, but rustfmt's
  default `reorder_modules = true` sorts contiguous `mod` declarations alphabetically — keeping e.g.
  `grid, editor, connect, session, profiles, explorer, app` fails `cargo fmt --check`. Declarations are
  therefore alphabetical (as the M-cards left them); all required modules are present. `store/mod.rs` is
  `db, favorites, history, profiles, secrets` rather than the architecture's `db, profiles, secrets,
  history, favorites`. Accepted trade-off: fmt-green is an acceptance criterion, order is cosmetic.
- `rusqlite` `bundled` compiles SQLite from C (`libsqlite3-sys 0.39.1`): first build in a fresh target dir
  pays that cost; the shared target dir `/Users/rhino/.cache/mssql-ui-target` already has it.

KANBAN-DONE N-01
