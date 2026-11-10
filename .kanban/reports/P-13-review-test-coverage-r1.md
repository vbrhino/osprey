# P-13 review — test-coverage, round 1

`cargo fmt --check`, `clippy -D warnings`: clean. `cargo test cell_view`: 13 passed.

## Findings

- `src/ui/cell_view.rs:139-146` — text inside an element that also has child elements (mixed content, e.g. `<a>note<b/></a>`) is not covered: deleting the whole `else if child.is_text()` branch keeps all 13 tests green. The AC says "text … kept", and with that branch gone this text is silently dropped from the view and the copy. Add e.g. `prettify("<a>note<b/>tail</a>") == (Xml, "<a>\n  note\n  <b />\n  tail\n</a>")`.
- `src/ui/cell_view.rs:64-70` / `:336-345` — only the `XML` label is asserted. `Pretty::Json => "XML"` or `Pretty::Text => "JSON"` would pass every test, but the AC requires `JSON`/`XML`/`Text` labels. Assert the label for a JSON value and a plain-text value as well, e.g. by turning `a_pretty_cell_is_labelled_and_drawn_monospace` into a loop over the three kinds.
- `src/ui/cell_view.rs:32` — XML detection after trimming is untested (the JSON side has `json_is_found_after_the_padding`). Changing `trimmed.starts_with('<')` / `pretty_xml(trimmed)` to use `text` does not break anything today because roxmltree rejects leading whitespace. With `text`, a padded XML column falls back to `Text`, and no test catches it. Add a case like `prettify("\n  <a/>\n").0 == Pretty::Xml`.

VERDICT: rework
KANBAN-DONE P-13
