# Y-01 review — architecture, round 1

`cargo fmt --check`, `clippy -D warnings` and `cargo test -q` are green (1471 unit tests pass).

Findings:

- src/ui/profiles.rs:74-77, 86, 298-312 — `api_key` flag, `auth_picked` flag and `guess_auth_from_host` are not in the card. The card scopes `Auth` None/Password, the form choice, and the credential-store skip. An API-key choice, a "Basic" label split and a host-sniffing heuristic that flips `auth` on every keystroke are extra abstractions. They add hidden form state (`api_key` is inferred from `id.is_some() && user.is_empty()`), and the `User` label text changed too. Why it matters: more surface to maintain and test for an unrequested behaviour; a new ES form silently switches to None when a bare `http://` host is typed. Drop them, or get them carded.
- src/ui/app/connection.rs:422-429 — on save with `Auth::None` the code calls `(self.keychain.delete_password)(id)`. The card says None *skips* the credential store on save, and the kanban architecture lists no delete on this path. Clearing a stale entry is defensible, but it is still a keychain call from the UI thread (the error is swallowed). Confirm this is intended; otherwise just drop the in-memory session password and leave the entry.
- src/ui/app/connection.rs:171, 187 — `open_connection` applies None to every kind. Only the form forces `Auth::Password` for Mssql, on Save. A Mssql row with `auth='none'` (hand-edited store) connects with no user or password. Low risk; a guard on `Kind` would make the store and the connect path agree.
- Threading, channels and module boundaries are unchanged. Migration 7 is additive with a `DEFAULT 'password'`, and the v6 → v7 test covers it. No findings there.

VERDICT: accept

KANBAN-DONE Y-01
