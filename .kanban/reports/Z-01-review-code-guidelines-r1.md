# Z-01 review — code-guidelines, round 1

Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all pass. No `#[allow]` added, no dead code found.

Findings (minor, none a defect):

- src/ui/profiles.rs (draw_auth_choice, click handler) — the `if *choice == WINDOWS_AUTH … else if *choice == NO_AUTH … else` chain compares display strings to derive `Auth`; a `match *choice { WINDOWS_AUTH => …, NO_AUTH => …, _ => … }` is the idiomatic form and reads as one decision. Taste only.
- src/ui/app/tests/es.rs, redis.rs — `es_profile(..)` / `redis_profile(..)` is called twice in one struct-update expression (`cfg: ConnConfig { auth, ..x().cfg }, ..x()`); bind once to a local, mutate `cfg.auth`. Taste only.
- src/conn/config.rs:5 — `conn` now imports `crate::store::profiles::Auth` (conn → store dependency). Acceptable, but worth a conscious look at layering.

VERDICT: accept

KANBAN-DONE Z-01
