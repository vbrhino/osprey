# Y-32 review — architecture (r1)

Checked: `git diff build...HEAD`; fmt, clippy `-D warnings` and `cargo test -q` all pass (1725 passed).
Scope is clean: only `store/settings.rs`, `ui/app*`, `ui/profiles.rs` and tests change. `Preferences.reconnect_at_start`
matches `.kanban/architecture.md` (Start group, default on). No new traits or generics. The UI never blocks:
`open_connection` hands the connect to the DB thread through the existing backend channel.

Findings:
- src/ui/app/connection.rs:~352 — `password_is_stored` calls `read_password`, then `open_connection` calls it again. On the OS-keychain path that is two keychain reads per profile at start, and a keychain that asks for consent could ask twice. Minor; reading once and passing the result in would avoid it. Not a defect.
- src/ui/app/connection.rs:~351 — profiles with `Auth::None` skip the password check, matching `open_connection`. A `Lookup::Locked` vault (locked at start) counts as "not stored", so no unlock prompt opens. Correct for the card.
- src/ui/app/view.rs:~558 — no blank line before the doc comment of `show_start_preferences`. Same as the neighbouring functions; not a finding.

No actionable defects in this facet.

VERDICT: accept
KANBAN-DONE Y-32
