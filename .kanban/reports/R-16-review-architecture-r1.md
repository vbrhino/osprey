# R-16 review — architecture (round 1)

Scope checked: `git diff build...HEAD` (2 commits). Files: `src/es/{protocol,worker}.rs` (new), `src/es/mod.rs`
(+2 `pub mod`, as architecture line 218 lists), `src/db/protocol.rs` (2 events), `src/ui/app.rs` (1 arm),
`src/ui/session.rs` (2 arms), `tests/live_es.rs` (new). No `Cargo.toml`/`lib.rs` change.
Public surface matches architecture 1111–1128 exactly: `EsConfig` fields + hand-written `Debug`,
`from_conn(&ConnConfig) -> Self`, `EsCommand` six variants, `EsHandle { commands, events, cancel }`,
`spawn(notify) -> EsHandle`, `Event::EsListed`/`EsListFailed` fields. Threading: own `std::thread`, ureq agent
owned by the worker (`Cluster`), `std::sync::mpsc` both ways, UI never waits. Shape mirrors `kv::worker`
(`Uplink`, `handle` → bool, cancel reset at Execute). No new traits/generics.
`cargo fmt --check`, `clippy -D warnings`, `cargo test -q`: all green (936 unit passed).

## Findings (none blocking)

- `src/ui/session.rs:106-108` — two ignore arms outside the card's named files. Forced by the exhaustive
  `match` on `Event`, mirrors the `KeysScanned`/`ScanFailed` arms; keep, but the card's scope line should
  have named it.
- `src/es/worker.rs:38` — `CAT_ALIASES` adds `&s=alias`, not in architecture's literal
  `GET /_cat/aliases?format=json&h=alias,index`. Harmless (stable order); either drop it or update the
  architecture line so R-17 reads one truth.
- `src/es/worker.rs` `endpoint()` (≈l.478) — second derivation of "the endpoint" next to
  `es::readonly`'s, without its percent-decoding / `//` collapse. They can disagree (`GET /%5Fcat/indices`:
  gate sees `_cat`, worker adds no `format=json`, user gets a text table as one leaf). Low impact; worth
  a one-line note or sharing the readonly helper later, not a rework item here.

VERDICT: accept

KANBAN-DONE R-16
