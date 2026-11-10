# P-13 implement — round 1

## Changed

- `src/ui/cell_view.rs` (only file, +429): `Pretty`, `prettify`, `show_cell` exactly as in
  `.kanban/architecture.md`, plus private helpers `Pretty::label`, `pretty_xml`, `write_element`,
  `write_name`, `write_closing_tag`, `added_namespaces`, `escape`. No public item beyond the three,
  no `Cargo.toml` change, no `unwrap`/`expect` outside tests, no `#[allow(..)]`.

## Decisions a reviewer should check

- **Namespace declarations are kept.** `roxmltree` treats `xmlns…` as namespaces, not attributes, and
  reports names without their prefix. Printing local names only would collide two attributes that
  share a local name (`xsi:type` and `sql:type` → two `type=`) and leave every prefix in the copied
  text undeclared. `added_namespaces` prints the namespaces an element adds to its parent's scope, and
  `write_name` re-attaches the prefix bound to a name's namespace (`Node::lookup_prefix`).
- **Whitespace is layout here.** Text nodes that are only whitespace are dropped, an element's text is
  trimmed, an element without element children is printed inline (`<b>hi</b>`), one without content is
  self-closed (`<c />`). Mixed content keeps document order (text lines and child elements alternate).
- Comments and processing instructions are dropped, as the brief allows; a document opening with
  `<?xml …?>` still prettifies. A CDATA section comes back as escaped text, which parses the same.
- `escape` covers `& < > "` in both text and attribute values, so the copied text parses as XML again.
- `show_cell` draws the value as a selectable monospace `Label` in a vertical `ScrollArea` — read-only
  by construction, no `TextEdit` to type into. Long lines wrap instead of scrolling sideways.
- `prettify` runs per frame inside `show_cell`. One cell, no cache. If P-14 shows a multi-megabyte XML
  column and repaints become visible, the caller can prettify once and pass the result.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt`: no changes left, `cargo fmt --check` clean.
- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test -q`: 303 passed, 0 failed, 3 ignored (lib); 22 ignored (`tests/live.rs`); 2 passed
  (example tests). 13 of the lib tests are new.

## Tests (13, each mutation-checked)

Each mutation below was applied in turn and broke exactly one test, then reverted:

| mutation | test that failed |
|---|---|
| `serde_json::to_string` instead of `to_string_pretty` | `json_is_written_one_value_per_line` |
| detect on the raw value instead of the trimmed one | `json_is_found_after_the_padding` |
| any value serde parses counts as JSON | `only_an_object_or_an_array_counts_as_json` |
| no indent before the closing tag | `xml_indents_each_element_one_level_deeper` |
| whitespace text nodes kept | `the_whitespace_between_elements_is_dropped` |
| `&` written unescaped | `text_and_attribute_values_are_escaped` |
| namespace declarations dropped | `namespace_declarations_and_prefixed_names_are_kept` |
| prefixes dropped (local names only) | `namespace_declarations_and_prefixed_names_are_kept` |
| no kind label in the header | `a_pretty_cell_is_labelled_and_drawn_monospace` |
| `.monospace()` removed | `a_pretty_cell_is_labelled_and_drawn_monospace` |
| NULL in normal instead of weak text | `null_shows_the_word_in_weak_text` |
| Copy sends the raw column value | `copy_takes_the_prettified_text` |

The egui tests run headless (`Context::run_ui`), read the drawn text with its `TextFormat` (colour for
weak, font family for monospace) and press the Copy button, reading
`OutputCommand::CopyText` from the platform output — the same route the real clipboard takes.

## Left open

- Nothing in scope is unfinished. `show_cell` has no caller yet: P-14 (`app: export, cell viewer`)
  opens it from the grid's selected cell.
- Committed on this branch: `1c1074d`. Not pushed.

KANBAN-DONE P-13
