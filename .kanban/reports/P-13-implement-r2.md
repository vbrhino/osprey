# P-13 implement — round 2

Round 1 verdicts: architecture accept, code-guidelines accept, test-coverage **rework**. All findings
from the three reports are addressed. Only `src/ui/cell_view.rs` touched (+126 / −37).

## Test-coverage findings (rework) — fixed

- **Mixed content untested** — new `text_between_child_elements_keeps_its_place`:
  `prettify("<a>note<b/>tail</a>") == (Xml, "<a>\n  note\n  <b />\n  tail\n</a>")`. Deleting the
  `NodeType::Text` arm in `write_element` now fails a test; in round 1 it did not.
- **Only the `XML` label asserted** — `a_pretty_cell_is_labelled_and_drawn_monospace` is now
  `every_cell_is_labelled_and_drawn_monospace`, a loop over `{"a":1}` → `JSON`, `<a><b/></a>` → `XML`,
  `last login: Monday` → `Text`, asserting the label and the monospace font for each.
- **XML detection after trimming untested** — `json_is_found_after_the_padding` is now
  `padding_does_not_hide_json_or_xml`, asserting `"\n  [1,2]  \n"` → `Json` **and** `"\n  <a/>  \n"` → `Xml`.

## Architecture / code-guidelines findings — fixed

- **`prettify` ran on every frame** (raised by both reviewers). `show_cell` now takes the pretty text
  from `prettified`, which keeps `(value, kind, Arc<str>)` in egui's temp data under
  `make_persistent_id("cell view prettified")` and re-prettifies only when the cell text differs.
  The `Arc<str>` is cloned per frame, so a repaint neither parses nor copies the text. Measured with a
  temporary counter in `prettify`: 5 frames of the same cell → 1 parse; 5 different cells → 5 parses.
  Guarded by the new test `the_viewer_follows_the_cell_it_is_shown` (a viewer shown another cell must
  drop the old text). Removing the `shown.value != value` check fails it.
  Note: the lookup must happen outside the widget drawing — `ctx.data_mut` holds egui's context lock,
  and drawing inside it panics (`epaint::mutex` "already borrowed"); that is why `prettified` returns
  the pair instead of drawing from the cache.
- **`format!` per prefixed name** (`:161`) — `write_name` pushes prefix, `':'`, local straight into `out`.
- **`INDENT.repeat(depth)` per element and per text line** (`:85`, `:144`) — replaced by
  `push_indent(out, depth)`, no allocation.
- **`.filter(is_element).count()`** (`:113`) — now `!element.children().any(|child| child.is_element())`.
- **if-chain on node kind** (`:136`) — now `match child.node_type()` with `Element` / `Text` / `_`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt`: no changes; `cargo fmt --check` clean.
- `cargo clippy --all-targets -- -D warnings`: clean. No `#[allow(..)]`, no `unwrap`/`expect` outside tests.
- `cargo test -q`: 305 passed, 0 failed, 3 ignored (lib, 15 of them `cell_view`); 22 ignored
  (`tests/live.rs`); 2 passed (example tests).

## Mutation check of the new and changed tests

Each mutation was applied in turn, failed the named test and nothing else, then reverted:

| mutation | test that failed |
|---|---|
| `NodeType::Text` arm emptied (mixed content dropped) | `text_between_child_elements_keeps_its_place` |
| `Pretty::Json => "XML"` | `every_cell_is_labelled_and_drawn_monospace` |
| `Pretty::Text => "JSON"` | `every_cell_is_labelled_and_drawn_monospace` |
| XML detection on the raw instead of the trimmed value | `padding_does_not_hide_json_or_xml` |
| cache never re-prettified (`shown.value != value` removed) | `the_viewer_follows_the_cell_it_is_shown` |
| no indent before the closing tag | `xml_indents_each_element_one_level_deeper` |
| prefix lookup removed (local names only) | `namespace_declarations_and_prefixed_names_are_kept` |
| namespace declarations dropped | `namespace_declarations_and_prefixed_names_are_kept` |
| `&` written unescaped | `text_and_attribute_values_are_escaped` |
| whitespace text nodes kept | `the_whitespace_between_elements_is_dropped` |
| any value serde parses counts as JSON | `only_an_object_or_an_array_counts_as_json` |
| `.monospace()` removed | `every_cell_is_labelled_and_drawn_monospace` |
| NULL in normal instead of weak text | `null_shows_the_word_in_weak_text` |
| Copy sends the raw column value | `copy_takes_the_prettified_text` |
| `to_string_pretty` → `to_string` | `json_is_written_one_value_per_line`, `copy_takes_the_prettified_text` |

## Left open

- Nothing in scope. `show_cell` still has no caller: P-14 (`app: export, cell viewer`) wires it to the
  grid's selected cell. The cache is per viewer `Ui`, so P-14 gets one entry per open viewer for free.
- Commits on this branch, not pushed: `1c1074d` (round 1), `5d90c1c` (round 2).

KANBAN-DONE P-13
