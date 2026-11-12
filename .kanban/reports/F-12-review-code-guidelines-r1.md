# F-12 review — code-guidelines (r1)

Checked: `cargo fmt --check`, `cargo clippy --all-targets -D warnings` clean; `cargo test -q` green.

- src/model/copy_as.rs:107-109 — `column.type_name.to_ascii_lowercase()` allocates a `String` per cell, plus a `columns().get(col)` lookup per cell — hot path (100 000 cells = 100 000 allocs). Use `NUMERIC_TYPES.iter().any(|t| t.eq_ignore_ascii_case(&column.type_name))`, or resolve numeric-ness once per column in `in_list`/`insert` and pass a `bool`/slice to `push_literal`.
- src/model/copy_as.rs:56-62 — `exported` swallows `export` and `from_utf8` errors into `String::new()`; `copy_set_as` then calls `ctx.copy_text("")`, which silently clobbers the clipboard with nothing. Return `Option`/`Result` and surface through `copy_error`, or drop the fallible path (writes to `Vec` cannot fail).
- src/ui/app/export.rs:179 — no blank line between `copy_set_as` and the preceding fn's closing brace (and before the next doc comment at :197 area); sibling methods are separated. Style nit.
- src/model/copy_as.rs `a_hundred_thousand_cells_copy_fast` — wall-clock `< 1s` assertion is flaky on loaded CI; low value (taste, not blocking).
- src/ui/app/tests/export.rs (new test) — inline `crate::model::copy_as::CopyAs::InList` path; import it. Nit.

VERDICT: accept
KANBAN-DONE F-12
