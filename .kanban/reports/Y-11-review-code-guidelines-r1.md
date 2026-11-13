# Y-11 review: code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: all clean.

Findings (minor, none blocking):
- src/ui/app/tests/passwords.rs:~560-600 — the kittest harness builder (size, accessibility off, theme setup) is repeated 3x (`the_session_store_offers_no_save_checkbox...`, `vault_prompt`) — extract a small helper; taste only.
- src/ui/app/connection.rs:241 — `.get(..).cloned()` copies the password once per saved connect — needed, since `write_password` takes `String` and the session copy must stay; cold path, no action.

No dead code, no `#[allow]`, `let ... else` / `match` used idiomatically, new state (`save_when_open`) cleaned up on `close_link` and on consume.

VERDICT: accept

KANBAN-DONE Y-11
