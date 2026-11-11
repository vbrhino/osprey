# R-18 — review: architecture (round 1)

Scope checked: `git diff build...HEAD` (6fde74c, 160749d) against `.kanban/architecture.md`
("Engines", "Interfaces: engines, Elasticsearch, test seam"). `cargo fmt --check`, `clippy -D warnings`,
`cargo test` all green (949 unit tests pass).

Conformance:
- `Kind::Elastic`, `ALL: [Kind; 3]`, label/display/port/caps match the fixed signatures and table;
  `check_read_only` = `parse_console` → `es::readonly::check_read_only` per request, parse error → `Refused`.
- `Backend::Es(EsHandle)` answers every verb; `connect` uses `EsConfig::from_conn`; channels stay
  `std::sync::mpsc`; the ES thread owns the client; the UI only sends commands (no blocking).
- Spawner added through `with_worker` like `spawn_kv`; `open_link` dispatches by `Kind` exhaustively.
- Engine-specific commands still go through `link.rs`/`send_to`/`send_kv`; ES answers SQL and Redis
  commands with `"<what> is not available on Elasticsearch"`, as the architecture asks.
- Files touched outside the card's list (`connection.rs`, `panels.rs`, `editor.rs`, `tests/uat/support.rs`)
  are forced by the exhaustive matches or by the editor-hint criterion; no `Cargo.toml`, `lib.rs` or
  `mod.rs` changes. `FieldLabels` and `validate_address` are small private helpers, not abstractions.

Findings:
- src/ui/conn_tree.rs:188 (unchanged, but now reached by ES) — the sidebar branch `!caps().catalog` →
  Redis `KeyTree` is in effect an "is Redis" test; a connected ES link now shows the Redis key filter,
  and Enter there fails the tab with "Redis commands is not available on Elasticsearch". Matters because
  it is the kind-branch the architecture forbids and is user-visible until R-19 lands `IndexTree`.
  Not a rework item for R-18 (tree is R-19 scope); R-19 must replace this branch with a match on
  `link.kind()` / `Backend`, not add a second cap test.

VERDICT: accept
KANBAN-DONE R-18
