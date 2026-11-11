# R-19 implement r1

## Changed
- `src/ui/link.rs`: `Link.indices: IndexTree`
- `src/ui/conn_tree.rs`: ES links draw `IndexTree`; asks its listing via `request()`; `TreeAction::{OpenIndex, Es}`
- `src/ui/tabs.rs`: `Tab.index`, `Tabs::open_index` (reuse per profile, script `GET /<index>/_search` + body) + test
- `src/ui/app.rs`: `EsListed`/`EsListFailed` -> that link's tree; tree reset on `Connected`
- `src/ui/app/connection.rs`: `indices` init, `send_es`, routing of the two new actions
- `src/ui/app/panels.rs`: `open_index_tab` (opens tab, runs it)
- `src/ui/app/tests/{es,mod}.rs`: 3 app tests (list+click runs search, command to own thread, reset on connect)

Index tabs have `table: None`, so local header sort works as for any free query tab.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` — green.

## Open
- Body in the brief lacks a closing brace; used valid JSON `{"size": 1000, "query": {"match_all": {}}}`.

KANBAN-DONE R-19
