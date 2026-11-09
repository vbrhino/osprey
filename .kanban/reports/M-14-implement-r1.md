# M-14 — implement report (r1)

## Changed

| File | What |
|---|---|
| `examples/bench_ingest.rs` (new, 139 lines) | the ingest benchmark |

Nothing else touched; `Cargo.toml` unchanged, no new dependency.

Shape:
- `main() -> Result<(), Box<dyn Error>>`, no `unwrap`/`expect`; asserts `row_count() == 1_000_000`, then prints the acceptance line.
- `ingest(rows)` — the loop: 10 × `push_cell(|text| write_cell(data, text))` into `Batcher::current()`, `row_done(Instant::now())`, `ResultSet::append` of every chunk into one final set, closing `flush()`. `Batcher::new(columns, 2_000, 50 ms)` as the worker uses.
- `row()` builds the ten `ColumnData` values once (`5 × I32`, `5 × String(Cow::Borrowed(&'static str))` from `WORDS`); the loop only references them — no `format!`, no per-cell allocation.
- Two tests at the bottom: tail rows of the last partial chunk survive the flush; each column holds its own value (row array vs `SCHEMA`).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green (`cargo` = `~/.cargo/bin/cargo`): clippy `Finished dev profile`, `79 passed; 0 failed; 2 ignored`.

Acceptance run:

```
$ cargo run --release --example bench_ingest
ingest 1000000 rows x 10 cols: 124 ms, 46.7 MB text, 8088349 rows/s   (exit 0)
```

Repeat runs: 106 ms / 100 ms / 124 ms — target < 1000 ms met with ~8× margin. Text 46.7 MiB, arena `ends` 10 M × 4 B = 38.1 MiB.

## Notes / open

- Plain `cargo test -q` compiles examples but does not run their `#[test]`s; the two tests here run with `cargo test -q --example bench_ingest` (2 passed). Cargo behaviour, not a card choice — the standards ask for tests at the bottom of the file.
- MB is printed as MiB (bytes / 1024²), one decimal; ms and rows/s as whole numbers.
- Committed on `kanban/M-14`: `7197eb6 M-14: Ingest benchmark example`. Not pushed.

KANBAN-DONE M-14
