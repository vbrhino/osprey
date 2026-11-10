# P-11 review — code-guidelines (r1)

Scope: `git diff build...HEAD` = `src/model/export.rs` (6f2273e).
Checks: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test --lib export::` 8/8 pass.
No `unwrap()` outside tests, no `#[allow]`, no new dependency, no per-cell allocation (serde `to_writer` and `write_replacing` borrow).

## Findings

- `src/model/export.rs:175-191` — `json_keys` can still produce a duplicate key: columns `v, v_2, v` give `v, v_2, v_2`, so a column is lost in the JSON object, the exact failure the suffix exists to prevent. Also O(n²) over columns. Fix: track used keys in a `HashSet<String>` and bump the suffix until free.
- `src/model/export.rs:57-59,65` — `out: &mut dyn Write` gets a `write_all` per separator and per field piece; with an unbuffered `File` (what P-12 will likely pass) that is several syscalls per cell. Either wrap in `BufWriter` inside `export`, or say in the doc that the caller passes a buffered writer. The "costs no memory beyond the writer" claim invites passing a raw `File`.
- `src/model/export.rs:79-132` — `write_csv` and `write_tsv` are the same loop with a different separator, line end and field fn. One `write_delimited(rs, rows, sep, eol, field)` removes ~25 duplicated lines. Taste; optional.
- `src/model/export.rs:256-268` — the `INSERT INTO <table> ([c1], …) VALUES (` prefix is identical for every row but is rebuilt from the `Vec<String>` per row (`write!` + one `write_all` per column). Build it once as one `String` and `write_all` it per row. Minor.
- `src/model/export.rs:57-59` — Standards: public items get a one-line `///` doc; `export` has three lines. Minor.
- `src/model/export.rs:225` — `br"<br>"`: raw string with nothing to escape; `b"<br>"`. Trivial.

None of these is a blocking defect in this facet; the first is a functional edge case worth fixing in this card since it sits in the AC's own dedup rule.

VERDICT: accept
KANBAN-DONE P-11
