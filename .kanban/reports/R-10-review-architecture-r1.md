# R-10 review — architecture, round 1

Checked: `git diff build...HEAD`, `.kanban/architecture.md` (engine/mod.rs interface), fmt/clippy `-D warnings` clean, `cargo test -q` 898 passed.

Findings:

- src/ui/app/run.rs:173 — `App::kind` falls back to `Kind::default()` (Mssql) when no link is open — a silent default; harmless today (every caller has already checked the link is open, and `link.profile` is a connect-time snapshot), but a future caller on a closed profile would classify Redis scripts with the SQL classifier. Non-blocking; R-12's `Backend::kind()` replaces it.
- src/ui/app/run.rs:164 / :195 — the gate now keys on `link.profile.kind` while the plan guard at :195 still keys on `link.is_kv()` (backend). Two sources of truth until R-11/R-12; consistent in practice, since the backend is built from the profile kind. Out of scope here; no action.

Scope and signatures match the architecture: `Kind`, `Caps`, `ALL`, `label`, `parse`, `display`, `caps`, `default_port`, `check_read_only`; `store::profiles` re-exports `Kind`; `decide(kind, …)` replaces `decide`/`decide_kv`; the Redis line-wise classifier moved into `engine` as a private fn; no `Kind::` match left for ports in `ui/profiles.rs`. No extra traits or generics. Only the files the card names changed (plus the required `ui/app/run.rs` callers). Threading untouched.

VERDICT: accept

KANBAN-DONE R-10
