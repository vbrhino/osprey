# M-05 — implement r1

## Changed

- `src/conn/config.rs` (+93): `ConnConfig` (fields `host`, `port`, `database`, `user`, `password`,
  `trust_cert`, `encrypt`, derives `Clone, Debug, PartialEq, Default`), `to_tiberius()`,
  `display_name()`, `#[cfg(test)] mod tests` with 3 tests. Nothing else touched; no `Cargo.toml` change.

## Implementation

`to_tiberius` builds `tiberius::Config::new()` and calls, in order: `host`, `port`,
`database` only when `Some`, `authentication(AuthMethod::sql_server(user, password))`,
`trust_cert()` only when `trust_cert`, `encryption(Required | Off)` from `encrypt`.
No ADO string, no extra public items, no `unwrap`/`expect`, no `#[allow(..)]`.

## Tests (each catches one plausible bug)

| Test | Bug it catches |
|---|---|
| `to_tiberius_addresses_the_configured_host_and_port` | a dropped `host`/`port` setter — tiberius silently falls back to `localhost:1433` (port 14330, host `db.internal` chosen so the fallback is visible) |
| `display_name_names_the_database` | database dropped or wrong separator in `user@host:port/db` |
| `display_name_omits_the_database_when_there_is_none` | dangling `/` when `database` is `None` |

Per the brief, criterion 3 (auth / database / trust_cert / encryption) is not tested: `tiberius::Config`
fields are `pub(crate)`, it has no `PartialEq` and no getters for those, so the only observable is
`get_addr()`/`Debug`. It is verified by reading the code above.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt`: no changes needed (file already formatted).
- `cargo clippy --all-targets -- -D warnings`: clean, no warnings.
- `cargo test -q`: `18 passed; 0 failed; 1 ignored` (the ignored test is M-03's 4 GiB capacity test).
  The 3 M-05 tests are present in `cargo test -- --list` and pass.

## Commit

`1ad7c06 M-05: ConnConfig with to_tiberius and display_name` (branch-local, not pushed).

## Open

- Nothing left in scope. `ConnConfig::default()` is `host: "" port: 0` (derive required by
  architecture.md); validating that is M-11's `validate`, not this card.

KANBAN-DONE M-05
