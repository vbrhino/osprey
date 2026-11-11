# R-27 implement r1

## Changed
- `src/ui/editor.rs`: `set_engine` also stores `caps().explain`; Explain button only drawn when true. Test: no Explain on Elasticsearch (existing test keeps it for SQL Server). (File is outside the listed boundaries; the button lives there.)
- `src/ui/app/view.rs`: database picker only when `caps().databases`; otherwise the current (default index) as weak text when non-empty.
- `src/ui/app/tests/es.rs`: test, ES bar shows `orders` and opens no picker.
- `src/es/worker.rs`: `list_indices` asks `GET /_cat/count/<index>?format=json&h=count` per listed index (after indices and aliases, same round); falls back to `docs.count` if the count request fails. Test extended with fake count response (12 vs Lucene 36).
- `src/ui/index_tree.rs`: truncated name has the plain full name as hover text; test: accessibility node of `shop-orders-2026` row carries the full name.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (971 passed).
- UAT suite (`cargo test --test uat -- --ignored --test-threads=1`, local ports): 8 passed.

## Open
- Accessible label was already the full text (accesskit ignores the visual truncation); test guards that. Only hover was added.

KANBAN-DONE R-27
