# Y-33 review — architecture, round 1

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all green. No `Cargo.toml` change. `lib.rs` only gains `pub mod pulsar`. Threading holds: own worker thread, `std::sync::mpsc`, `Handle<PulsarCommand>`, UI never blocks. Allow list, token and worker follow the analysis §4/§6.

## Findings

1. src/pulsar/worker.rs:147 — `agent()` leaves ureq's default redirect following (10 hops) on. The gate judges only the request path; a 3xx from the broker or proxy to another path is followed and never re-checked, so the "fails closed" allow list (peek, `?getPreciseBacklog`, `/admin/v3`) can be sidestepped by a redirect. Set `.max_redirects(0)` on the broker agent; a 3xx then reports as a status.
2. src/pulsar/token.rs:~86 — `LONGEST_LIFETIME.as_secs().min(UNKNOWN_LIFETIME.as_secs())` is an obscure way to write `UNKNOWN_LIFETIME.as_secs()` (always 300). Misleads the reader about which constant rules. Use the one constant.
3. src/ui/app.rs:415 — `App::spawners(..)` is a forwarding constructor for the `Spawners` struct, used once; the literal at line 401 builds the same struct inline. Extra indirection nobody needs; build `Spawners { .. }` at the call site and drop the fn.
4. src/pulsar/{reply,token,worker,readonly}.rs — Pulsar imports helpers from the Elasticsearch engine (`es::protocol::base64`, `es::readonly::percent_decode`, `es::worker::encode_non_ascii`, `es::reply::{JsonKind, flatten, meta, push_cell}`), and six es items were widened to `pub(crate)`. One engine now depends on another's internals; a later ES change can break Pulsar. Reuse is right (no duplicate code), but the home is wrong — low priority: move them to a neutral module in a follow-up, or accept and note it in architecture.md. Also es/reply.rs `type_name` doc was reworded to "server type name" while it still returns Elasticsearch names (`long`, `keyword`).
5. src/pulsar/worker.rs:255 — the `req.method != Method::Get` branch after `check(req)` is unreachable (`check` already refuses every non-GET) and untested. Intended as the second net; either keep it and test it by calling `request` with a POST, or drop it. (Check the card's "worker refuses every non-GET before any socket" is covered by a test on `request`.)
6. .kanban/architecture.md — the Pulsar section lists no files or public signatures (the Elasticsearch section does at ~224 and ~1119–1160), so "implements the exact signatures listed there" cannot be checked. `src/pulsar/{token,reply,console}.rs` and `ConnConfig`'s four new Pulsar fields (`tenant`, `namespace`, `issuer_url`, `audience`) are undocumented there. Card gap, not a code defect.

## Not findings
- `Box<ConnConfig>` in `db/worker.rs` and the `perf_frames.rs` spawner are forced by the bigger `ConnConfig` / new spawner; clippy-driven, fine.

VERDICT: rework
KANBAN-DONE Y-33
