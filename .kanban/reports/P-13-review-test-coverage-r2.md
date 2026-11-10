# P-13 review — test-coverage, round 2

`cargo fmt --check`, `clippy -D warnings`: clean. `cargo test cell_view`: 15 passed.

## Round-1 findings

- Mixed content: fixed. `text_between_child_elements_keeps_its_place` fails if the `NodeType::Text` arm is dropped.
- Labels: fixed. `every_cell_is_labelled_and_drawn_monospace` asserts `JSON`, `XML` and `Text`, so a swapped mapping fails.
- Padded XML: fixed. `padding_does_not_hide_json_or_xml` asserts `Pretty::Xml` for `"\n  <a/>  \n"`.

## New code (`prettified` cache)

- `the_viewer_follows_the_cell_it_is_shown` fails if the cache is not replaced when the viewer gets another value. No new defect.

## Findings

None.

VERDICT: accept
KANBAN-DONE P-13
