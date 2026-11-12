# F-18 review — architecture facet (r1)

Checked: `git diff build...HEAD` (editor.rs, theme.rs, examples/perf_frames.rs). fmt, clippy `-D warnings`, tests pass. No change outside the three files; no `Cargo.toml`/`lib.rs`/`mod.rs` change; public `Editor::show` signature unchanged; no threading touched.

## Findings

1. src/ui/editor.rs:369-401 (`layouter`), `highlight`, `colored_job` — whole buffer is lexed and laid out, not "visible lines only" (architecture.md:1281). Cache hides it only while text, kind, width and scale stay equal. Every keystroke in a 50 000-line script re-runs `sql_spans`/`console_spans` over ~2.4 MB, copies the text twice (`to_owned` in `LaidOut` and in `LayoutJob`) and lays out all lines in the frame. `editor_scroll_50k` measures scroll only, after an unmeasured warm-up frame, so the cost is not covered. Why it matters: typing in the very script the card targets can blow the 16 ms budget; the stated architecture rule is not met. Fix: lex/lay out a window of lines around the visible range (comment/literal start state found by a cheap scan or carried per line), or at least add an `editor_type_50k` scenario to prove the frame holds.
2. src/ui/editor.rs:~1085-1100 `sql_spans`, `SQL_KEYWORDS` — hand-rolls a second T-SQL lexer (strings, `N'`, `[ ]`, `" "`, `@`, numbers, comments) beside `sql::lex::tokenize`; card says "SQL via the existing lexer". `tokenize` drops comments and errors on unterminated input, so it cannot be used as is, but nothing explains it and the two lexers can drift (e.g. `@@name`, `0x…` rules differ). Why: duplicated rules, ~550 lines of lexer + keyword table inside an already 2 600-line `ui/editor.rs`. Fix: extend `sql::lex` with a tolerant span mode that keeps comments, and reuse it; or move the highlighting into its own module and say why.
3. src/ui/editor.rs `paint_bracket_match`/`matching_bracket` — runs every frame, uncached; an unmatched bracket scans up to `BRACKET_REACH` (200 000) bytes, each step a binary search in `tone_at`. Why: constant per-frame cost for a caret next to an unmatched bracket in a big script. Fix: cache the result keyed by (caret, laid-out text) or lower the reach.
4. src/ui/editor.rs `paint_bracket_match` — `text[..byte].chars().count()` and the `from.min.x + 8.0` magic width (wrapped bracket) are O(n)/unnamed. Minor; name the constant or use the galley glyph width.

## Not findings
Tones/colours live in `ui::theme` as required; no traits or generics added; the `LaidOut` cache is one struct and justified by the scroll criterion.

VERDICT: rework

KANBAN-DONE F-18
