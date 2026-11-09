# M-14 review — code-guidelines (r1)

Scope: `git diff build...HEAD` = `examples/bench_ingest.rs` (+138), commit 7197eb6.

Checks run:
- `cargo fmt --check` — clean
- `cargo clippy --all-targets -- -D warnings` — clean
- `cargo test -q --example bench_ingest` — 2 passed
- `cargo run --release --example bench_ingest` — `ingest 1000000 rows x 10 cols: 104 ms, 46.7 MB text, 9608317 rows/s`, exit 0

Findings: none blocking.

- No `#[allow(..)]`, no `unwrap()`/`expect()` outside tests (`main` uses `?` into `Box<dyn Error>`; `assert_eq!` on `row_count()` is an AC).
- Hot loop borrows: `for data in &row` over a `[ColumnData<'static>; 10]` built once with `Cow::Borrowed`; no per-cell `String` or clone. `Instant::now()` per row matches `Batcher::row_done`'s contract.
- No dead code; every item documented; tests at the bottom in `mod tests`.

Nits (taste, no action required):
- examples/bench_ingest.rs:75-77 — `|(name, type_name)| (*name).to_owned()` could be `|&(name, type_name)| name.to_owned()`; setup code, off the hot path.
- examples/bench_ingest.rs:53-54 — `columns()` builds the schema twice; harmless (one-off setup), matches how `Batcher` and `ResultSet` each own their columns.

VERDICT: accept
KANBAN-DONE M-14
