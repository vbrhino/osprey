# Y-45 — implement report (round 1)

## What changed

**`src/ui/doc_view.rs`** (new) — one hit read back as the document it is.
- `pub struct Document { id, fields }` with `Document::of(&ResultSet, row) -> Option<Self>`, `id()`,
  `json()`; `pub fn cached(&egui::Ui, &Arc<ResultSet>, row) -> Option<Arc<Document>>` (read once per
  selected row, keyed on the set's `Arc` and the row, so no frame re-parses); `pub fn show(&mut Ui, &Document)`.
- The hits set carries `_source` flat (one column per dotted path, an array left as the cell's JSON
  text). `insert` re-opens the dotted paths into groups in the order the set has its columns;
  `shaped` turns a leaf array of objects into a `Table` (columns = the keys of its items, first-seen
  order, one row per item), any other array into a `List`, an object into a `Group`.
- `cell()` reads a cell by the kind its server type says (`model::sort::value_kind`, no new type
  list): array/object → the JSON text, Number → bare number, Bit → flag, else the text as it was.
- `_id` titles the pane and is never a field; `match`, `_index`, `_score` are skipped as columns the
  set carries around the document. A set with no `_id` column is no hit at all (`None`).
- Drawing: field lines (`name:` + scalar), `CollapsingHeader` for an object (`customer {1 fields}`)
  and for a scalar array (`tags [3 items]`, capped at `MAX_ARRAY_ITEMS`, the rest named), and a
  nested array as an `egui_extras::TableBuilder` at the body row height (`lines [2 items]`, columns
  `sku`/`qty`), so it virtualises like every other table.

**`src/ui/value_view.rs`** — `pub fn show_scalar(&mut Ui, &serde_json::Value)`: the leaf drawing that
was inside the JSON tree's `line()`, now shared by the tree and the document pane. No behaviour
change for the tree, the grid or the key/topic panes.

**`src/ui/app/view.rs`** — the pane of Y-40 now serves an index tab too.
- `show_value_pane` → `show_results_pane`: same panel (`VALUE_PANEL`), same fold to the strip, same
  stored width; it draws `show_document_body` for an index tab and `show_value_body` for a key tab.
- `show_document_body`: title = the picked hit's `_id` (strong), a `Copy as JSON` button that puts
  `Document::json()` (the whole `_source`) on the clipboard, `no hit picked` while nothing is picked,
  then `doc_view::show`. The row is the picked cell's row mapped through the grid's order, so a
  sorted or filtered tab reads the right hit; arrow keys move it because the grid owns the selection.
- new constants `COPY_AS_JSON`, `NO_HIT`.

**`src/ui/mod.rs`** — `pub mod doc_view;`.

## Tests

- `src/ui/doc_view.rs`: `a_hit_row_reads_back_as_its_document` (dotted path opens its group, nested
  array becomes a table with its keys as columns, raw JSON stays out of the pane),
  `the_document_copies_as_its_source` (flat columns → the `_source`: nested objects, numbers bare,
  text quoted), `a_field_the_hit_does_not_carry_shows_nothing` (NULL field has no line, `_id` is no
  field), `an_array_of_scalars_is_a_list_and_a_long_one_stops_at_the_cap`,
  `a_set_that_names_no_id_is_no_document`.
- `src/ui/app/tests/index_tabs.rs` (kittest, on the seeded two-hit result):
  `the_pane_shows_the_picked_hit_as_a_document` (acceptance: `created`, `customer_id`, `status`,
  `total` and the `lines` subtable with `sku`/`qty`),
  `the_pane_follows_the_hit_the_arrow_key_moves_to` (Down moves the pane to the next hit),
  `copy_as_json_puts_the_source_of_the_hit_on_the_clipboard` (acceptance: the clipboard holds exactly
  the `_source` object, compared as parsed JSON).
- `tests/live_es.rs`: `the_fixture_hit_reads_back_as_its_document` — fixture `shop-orders-2026`: the
  flat columns a real cluster answers become the order again, `customer_id` stays a number, every
  `lines` item keeps its `sku`/`qty`.
- `tests/uat/es.rs`: new scenario `a_picked_hit_reads_as_a_document_beside_the_grid` (click a hit →
  the field lines and the `lines` subtable with `sku`/`qty`, screenshot `document-pane`).
  `an_index_opens_as_hits_and_a_delete_is_refused` now scrolls the grid right before asserting the
  `_id` column: the pane takes the right of the results area, so the last column is reached by
  scrolling, exactly as a user reaches it.

## Verification

```
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q
```
→ exit 0, no warnings; 1971 lib tests + example/integration tests pass, 0 failed. The release-only
sort perf test did not fail in this debug run.

Live suites (prefix from the working rules):
```
cargo test --test live --test live_redis --test live_es --test uat -- --ignored --test-threads=1
```
→ live 108 ok, live_es 23 ok, live_redis 51 ok, uat 15 ok, 0 failed.

## Left open

- **Field order inside one object is the set's own order**, which is sorted: `es::reply::flatten`
  walks a `serde_json::Map` (no `preserve_order` in `Cargo.toml`, and dependency cards own that
  file), so the fixture's `lines` subtable draws `qty` then `sku`, not `sku` then `qty`. Top-level
  fields follow the order the search answered its columns in, which is what the grid shows. The
  tests name both keys without pinning their order.
- A field the hit carries as JSON `null` and a field it does not carry are the same cell (empty) in
  the hits set, so the pane shows neither and `Copy as JSON` leaves both out. Telling them apart
  would need the raw `_source`, which the set does not keep.
- A keyword column whose text happens to be a JSON array or object is read as that array — the same
  rule the grid's `N lines` summary already uses, so the pane and the cell agree.
- The pane is the index tab's and the key tab's; a free console tab that runs `GET /x/_search` by
  hand still has no document pane (it has the value pane's raw cell), as in Y-44.
- The pane's width, fold and store key are shared with the value pane (`value`), per the card's
  "same fold and width"; a per-tab width would need a new store key.

## Commits (branch `kanban/Y-45`, not pushed)

```
ee72713 Y-45: a set that names no document is no hit
56f9009 Y-45: the pane's list cap, its own kind names, and a test for the cap
fb53e34 Y-45: live and UAT checks on the fixture index, and the pane's own name
757d213 Y-45: the document pane beside the hits grid, with its tests
```

KANBAN-DONE Y-45
