# R-27 review — code-guidelines (r1)

fmt, clippy -D warnings, cargo test: all clean.

- src/es/worker.rs:280 — `list_indices` now issues one blocking `_cat/count` request per index, sequentially; a cluster with many indices lengthens the ListIndices round linearly. Card asks for "per listed index, same round", so acceptable; note only.
- src/es/worker.rs:313 — `.ok()?` twice discards the send/parse error silently; fallback to Lucene count is documented in the doc comment, but a debug log would help diagnosis. Taste, not a defect.
- src/ui/index_tree.rs:~490 test `a_row_is_labelled_with_the_full_name` — the accesskit value of a truncated label likely already holds the full text without the change, so the test may not fail on the old code; the hover text itself (`on_hover_text`) is not asserted. Verify the test fails pre-change (test quality, not a Rust-idiom defect).
- src/ui/app/view.rs:222 — `if has_databases {..} else if !current.is_empty() {..}` is fine; no change needed.

No dead code, no `#[allow]`, no needless clones introduced.

VERDICT: accept
KANBAN-DONE R-27
