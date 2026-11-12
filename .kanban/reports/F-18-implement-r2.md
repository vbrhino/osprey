# F-18 implement r2 (rework after reviews)

## Changed
- `src/ui/editor.rs`:
  - `matching_bracket` checks the byte against the bracket pair before the span lookup; `BRACKET_REACH` 200 000 -> 20 000; named `WRAPPED_BRACKET_WIDTH`, `WASH_RADIUS`.
  - `line_end` and `newline_after` folded; the backslash-quote scan of redis and JSON extracted to `escaped_end`.
  - `sql_spans` doc says why `sql::lex::tokenize` is not reused (drops comments, fails on unterminated input).
  - New tests: layout follows text and engine edits; unclosed and nested block comments; `--` end, doubled quote, escaped redis quote; console `"""` across lines; bracket pairing by depth in both directions with exact distances; no pairing in comments or quoted names.
- `src/ui/theme.rs`: test that every `Tone` has its own colour.

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (1414 lib tests, 15 perf_frames tests).

## Open
- Whole buffer is still lexed and laid out per text change (a `TextEdit` needs the full galley); typing in a 50 000-line script is not measured or budgeted. Scroll is (median 0.2 ms).
- Second keyword list next to `complete.rs::KEYWORDS`; `complete.rs` is outside the boundaries.
- Private helpers (`sql_spans` etc.) are tested through `Editor::show`, per the "no tests of private helpers" rule.

KANBAN-DONE F-18
