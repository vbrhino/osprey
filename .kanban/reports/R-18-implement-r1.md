# R-18 implement r1

## Changed
- `src/engine/mod.rs`: `Kind::Elastic` (label `elasticsearch`, display `Elasticsearch`, port 9200, caps all false); `ALL` = 3 kinds; `check_read_only` for ES = `parse_console` (parse error → `Refused`) then `es::readonly::check_read_only` per request. Tests: caps table, label text (store format), port, per-language classify, request-by-request, unparseable = write.
- `src/ui/link.rs`: `Backend::Es(EsHandle)` on every verb (kind, events, cancel_flag, connect via `EsConfig::from_conn`, execute, disconnect, shutdown).
- `src/ui/app.rs`: `spawn_es` field + `with_worker` param; `start` spawns `es::worker::spawn` (+11 lines net, unavoidable: field, param, spawner closure).
- `src/ui/app/connection.rs`: `open_link` spawns ES threads; `send_to` / `send_kv` fail an ES link with "<what> is not available on Elasticsearch"; `tab_kind()` split out of `tab_caps()`.
- `src/ui/app/panels.rs`: editor told the tab's engine before `show`.
- `src/ui/editor.rs`: private `hint` field + `pub(crate) fn set_engine(kind)`; ES hint `GET /index/_search — Ctrl+Enter or Run`. Test added.
- `src/ui/profiles.rs`: field labels per kind (`FieldLabels`), ES: `Host or URL`, `Default index (optional)`, `User (empty = API key in password)`; ES validation = host + port only (no user required). Tests: ES picked from selector → port 9200 + labels; ES saves without user, not without host.
- `src/ui/app/tests/{mod,es}.rs`: fake ES spawner (`app_on_es_workers`, `dead_es_spawner`); tests: ES profile → ES thread with base URL / `ApiKey` / default index / read_only; ES read runs and is logged under the ES `DbKey`; ES write on read-only opens the override dialog, confirm sends `allow_write`; cancel + disconnect reach the ES thread.
- `tests/uat/support.rs` (outside boundary, compiler-forced): `Kind::Elastic => "ES_TEST_PASSWORD"` arm.

Store: needs no change; it reads/writes via `Kind::label`/`Kind::parse` (label asserted in engine test).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` → green (lib 949 passed, 5 ignored; other suites ok).

## Deviations / open
- `Editor::set_engine` is `pub(crate)`, not in architecture.md: the fixed `show(ui, catalog)` signature leaves no other way to vary the hint. Redis keeps the SQL hint (unchanged behaviour).
- `Backend::connect`/`execute` keep the R-12 signatures already in the code (owned `ConnConfig`, `bool` return), not the `&ConnConfig` / `()` of architecture.md.
- For R-19: `conn_tree.rs` shows the Redis `KeyTree` for every non-catalog engine, so expanding an open ES connection sends a SCAN that fails the tab with "Redis commands is not available on Elasticsearch". `conn_tree.rs` is outside this card's boundary; R-19 replaces it with `IndexTree`.

KANBAN-DONE R-18
