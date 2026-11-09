# M-05 — review test-coverage r2

Scope: `git diff build...HEAD` (`src/conn/config.rs`, commits 1ad7c06 + 1e80618). `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` are clean: 20 passed, 1 ignored.

The r1 findings are resolved. For each likely bug in `to_tiberius`, a test now fails:

| Mutation | Caught by |
|---|---|
| drop `host`/`port` | `to_tiberius_addresses_the_configured_host_and_port` |
| drop `database` setter | `…applies_every_setting…` (`database: Some(..)`) |
| drop `authentication` (→ `AuthMethod::None`) / wrong user | `…applies_every_setting…` (`SqlServer(SqlServerAuth { user: "app"`) |
| drop `trust_cert()` | `…applies_every_setting…` (`bypass: true`) |
| unconditional `trust_cert()` | `…leaves_the_settings…` (`bypass: false`) |
| drop `encryption` / hard-code `Required` | `…leaves_the_settings…` (`encryption: Off`) |
| hard-code `Off` / inverted | `…applies_every_setting…` (`encryption: Required`) |
| `display_name` separator / dangling slash | the two `display_name_*` tests |

Residual limit: the password is redacted from `Debug`, so a wrong password can't be caught by these tests. This is documented on the `tiberius_debug` helper and acceptable.

## Findings

- `src/conn/config.rs` (comment above `to_tiberius_applies_every_setting_the_config_asks_for`) — nit. The comment says "only the bypass and the database prove the setters ran". The `auth` assertion also proves its setter ran, because the tiberius default is `AuthMethod::None`. The comment understates the test; it is not a coverage gap.

VERDICT: accept

KANBAN-DONE M-05
