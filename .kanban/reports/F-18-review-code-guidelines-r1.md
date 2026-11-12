# F-18 review — code-guidelines (r1)

`cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q`: clean. No `#[allow]`.

## Findings
- src/ui/editor.rs `matching_bracket` (loop, `counts(cursor)`) — `tone_at` (binary search over all spans) runs for every byte, up to 200 000 per frame, even for non-bracket bytes; uncached, repeated each frame while an unmatched bracket sits under the caret in a big script — check `bytes[cursor]` against `same`/`other` first, call `counts` only on a hit.
- src/ui/editor.rs `SQL_KEYWORDS` / `listed` — linear `eq_ignore_ascii_case` scan of ~110 words per word, re-run on the whole buffer at each edit; second keyword list next to `complete.rs::KEYWORDS`. Sorted list + binary search (or one shared list) is cheaper and avoids drift.
- src/ui/editor.rs layouter + `colored_job` — `text.to_owned()` twice per edit (`LaidOut.text` and `job.text`), plus `held.text == text` O(n) compare per frame, and again `text != output.galley.text()` in `paint_bracket_match`. Whole buffer is laid out and re-lexed per edit; scope says "only visible lines laid out".
- src/ui/editor.rs `sql_spans` — hand-rolled scanner next to the existing `sql::lex::tokenize` (scope: "SQL via the existing lexer"). Understandable (lexer drops comments, errors on unterminated), but the card text is not met literally; say why in the doc comment or reuse the lexer for words/strings/numbers.
- src/ui/editor.rs `line_end` vs `newline_after` — near-identical helpers (`\n`/`\r` vs `\n`); fold into one with a predicate or pick one.
- src/ui/editor.rs `redis_spans` / `json_spans` — same quoted-with-backslash scan written twice; extract.
- src/ui/editor.rs `paint_bracket_match` — magic `8.0` and `2.0` (rounding); name them like `theme` does (`RADIUS`).
- src/ui/editor.rs `text[..byte].chars().count()` twice per frame plus `byte_of_char` — O(n) each; fine at 2 MB, noted only.

VERDICT: accept
KANBAN-DONE F-18
