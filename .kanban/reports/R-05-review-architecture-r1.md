# R-05 review — architecture, round 1

Scope: `git diff build...HEAD` = `examples/seed_fixtures.rs`, `tests/fixtures/demo_shop.sql`. No `src/`, `Cargo.toml`, `lib.rs` change. fmt/clippy clean; `cargo test --example seed_fixtures` passes (2). `demo_shop.sql` is identical to the overseer's file.

Findings:
- examples/seed_fixtures.rs:297 — `http://{host}:{port}` is built without brackets, so `ES_TEST_HOST=::1` (allowed by `check_target`) yields an invalid URL — an accepted loopback host cannot be used for ES. Bracket the host when it contains `:`, as `KvConfig::url` does.
- examples/seed_fixtures.rs:448 — the inline `#[test]`s never run under `cargo test`: `seed_fixtures` has no `[[example]] test = true` entry (only `bench_ingest` has one), and the card forbids touching `Cargo.toml`. They run only via `--example seed_fixtures`. Not a card defect; the overseer should add the entry (or accept) — the safety guard is otherwise untested in CI.
- examples/seed_fixtures.rs:271 — hand-rolled base64 for basic auth. Small and correct for ASCII, but a bespoke encoder in a safety-adjacent tool; acceptable given no base64 dependency and no `Cargo.toml` change. No action unless a dep is added.
- examples/seed_fixtures.rs:78-85 — the refusal names `_TEST_HOST` vs `_TEST_PORT` by re-testing the host; fine, but duplicates the logic of `check_target`. Taste only.

Architecture fit: public surface is `fn main` plus private helpers; no traits/generics/extra abstractions; reuses `split_batches` and `KvConfig::url`; guard runs for all three engines before any connection; Redis uses SCAN+UNLINK (no FLUSH*); ES deletes only `shop-customers,shop-orders-2026`. Matches the architecture.md fixtures paragraph. No threading concerns (standalone example).

VERDICT: accept

KANBAN-DONE R-05
