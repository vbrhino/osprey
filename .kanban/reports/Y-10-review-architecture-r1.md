# Y-10 review — architecture, round 1

Checked: `git diff build...HEAD` (src/kv/worker.rs, src/es/worker.rs). fmt/clippy/test clean (1548 pass).

Findings:
- src/db/worker.rs:38,413,472,966 — SQL timeouts untouched; still the bare "connect timeout" with no host, port, seconds — scope says "same mapping for SQL and ES timeouts"; the SQL user gets no host/port/seconds. Gap in card scope (not in the three ACs).
- src/es/worker.rs:536-543 — ES message names `base_url` and seconds but not host/port separately, and has no "Check ..." hint; it also only covers `ureq::Error::Timeout` in `send`, with no test — scope asks for host, port, seconds and "what to check"; untested new branch.
- src/kv/worker.rs:452 `connect_text` — the TLS hint hardcodes "Azure Cache for Redis needs TLS on port 6380" for every host — misleading for non-Azure servers; low severity, taste.
- src/kv/worker.rs:379-410 — `test_connect_within`/`connect_within` add duration parameters only so tests can use short budgets; two thin wrappers each. Acceptable: no trait/generic bloat, threading untouched (sync, DB thread owns the client, no new channels). No change needed.
- Files touched stay within scope (no Cargo.toml, lib.rs, mod.rs). Test/open share `connect_within`, so wording is identical by construction.

VERDICT: rework

KANBAN-DONE Y-10
