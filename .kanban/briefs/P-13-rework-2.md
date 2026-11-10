# P-13 — Cell viewer: long text, JSON, XML

You implement card P-13 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/P-13-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Implement `src/ui/cell_view.rs` as in `.kanban/architecture.md`.

## Constraints
- XML pretty printer: walk `roxmltree` nodes, write elements with attributes in document order, escape
  `& < > "` in output; comments and processing instructions may be dropped.

## Boundaries
Only `src/ui/cell_view.rs`.

## Acceptance criteria
- [ ] a JSON object or array (after trimming) prettifies with 2-space indent; invalid JSON falls back to `Text`
- [ ] XML starting with `<` prettifies with 2-space indent per element depth, text and attributes kept, via `roxmltree`; invalid XML falls back to `Text`
- [ ] plain text returns unchanged as `Text`
- [ ] `show_cell`: column name, `JSON`/`XML`/`Text` label, a read-only scrollable monospace view, a `Copy` button; NULL shows `NULL` in weak text

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# P-13 review — test-coverage, round 1

`cargo fmt --check`, `clippy -D warnings`: clean. `cargo test cell_view`: 13 passed.

## Findings

- `src/ui/cell_view.rs:139-146` — text inside an element that also has child elements (mixed content, e.g. `<a>note<b/></a>`) is not covered: deleting the whole `else if child.is_text()` branch keeps all 13 tests green. The AC says "text … kept", and with that branch gone this text is silently dropped from the view and the copy. Add e.g. `prettify("<a>note<b/>tail</a>") == (Xml, "<a>\n  note\n  <b />\n  tail\n</a>")`.
- `src/ui/cell_view.rs:64-70` / `:336-345` — only the `XML` label is asserted. `Pretty::Json => "XML"` or `Pretty::Text => "JSON"` would pass every test, but the AC requires `JSON`/`XML`/`Text` labels. Assert the label for a JSON value and a plain-text value as well, e.g. by turning `a_pretty_cell_is_labelled_and_drawn_monospace` into a loop over the three kinds.
- `src/ui/cell_view.rs:32` — XML detection after trimming is untested (the JSON side has `json_is_found_after_the_padding`). Changing `trimmed.starts_with('<')` / `pretty_xml(trimmed)` to use `text` does not break anything today because roxmltree rejects leading whitespace. With `text`, a padded XML column falls back to `Text`, and no test catches it. Add a case like `prettify("\n  <a/>\n").0 == Pretty::Xml`.



