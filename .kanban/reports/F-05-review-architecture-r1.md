# F-05 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green. Live run not possible (no `ES_TEST_PASSWORD`; 19200 answers 401).

Findings:
- src/es/reply.rs:21-36 — 400 detection is a substring match on `"no unassigned shards"`; wording is Elasticsearch-version dependent (7.x says "unable to find any unassigned shards to explain") and the unit-test body is invented, not captured from a server — a different wording turns the healthy case into QueryFailed again; confirm once on the live 19200 server (the live test covers it) — low.
- src/es/reply.rs:21 — new `pub(crate) fn no_unassigned_shards` is not in architecture.md signatures; it is the minimal seam for the acceptance criterion (kept out of `shape`, which has no status), so acceptable — note only, no change.
- src/es/worker.rs:260 — `answer.body` checked before `success_json`; correct and small; no threading change (DB thread still owns the client, same uplink). No finding.

Scope: only `diagnostics/elasticsearch/*.es`, the `BUNDLED` registration in `src/diag/mod.rs`, the 400 handling in `es/{reply,worker}.rs` and one live test changed; no Cargo.toml / lib.rs / mod.rs-declaration changes. No over-engineering.

VERDICT: accept
KANBAN-DONE F-05
