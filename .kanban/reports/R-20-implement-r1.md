# R-20 — implement report (round 1)

Branch `kanban/R-20`, commit `cf179b9 R-20: Text sort folds case once per row`.

## Changed

- `src/model/sort.rs` (only file touched, +52 / −14)
  - `Key::Text(&'a str)` → `Key::Text(Cow<'a, str>)`.
  - `keys_of`: a `Text` column now builds its key through `folded(text)`; every other kind (and the
    unparseable cells of a `Number` column) stays `Cow::Borrowed`, so nothing is copied.
  - new private `fn folded(text: &str) -> Cow<'_, str>`: ASCII row stays borrowed (no allocation), a row
    with non-ASCII bytes is lowercased once into an owned `String`.
  - new private `fn compare_folded(a: &str, b: &str) -> Ordering`: compares bytes with ASCII case
    folded. For an ASCII row that is its whole Unicode fold; for a row already lowercased it is a
    no-op, so the byte order equals the old `chars().flat_map(char::to_lowercase)` order.
  - `compare`: the per-comparison `chars().flat_map(char::to_lowercase)` fold is gone; `Text` calls
    `compare_folded`, other kinds still compare their bytes as they are.
  - new test `non_ascii_case_pairs_sort_like_folding_every_comparison` (`Zebra` / `Élan` / `élan` /
    `Bob` / `año`, ascending and descending).
  - public API unchanged: `ValueKind`, `value_kind`, `sort_order` — no new public items, no `#[allow]`,
    no `unwrap`/`expect` outside tests, `Cargo.toml` untouched.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: fmt no-op, clippy `Finished` with no warnings, `885 passed; 0 failed; 5 ignored`
(the 5 ignored are the pre-existing `#[ignore]` big-data tests). `model::sort` alone: 10 passed,
1 ignored — every pre-existing sort test passes unchanged, same order, same stability, same NULL
placement.

## Perf — `PERF_ONLY=sort_text_1m cargo run --release --example perf_core`

| run | median_ms | p95_ms |
| --- | --- | --- |
| before (HEAD `25dece8`) | 374.1 | 375.3 |
| before, full suite re-run | 369.1 | 376.9 |
| after (3 runs) | 119.9 | 123.2 |
| after (`PERF_RUNS=5`) | 123.6 | 126.4 |

Before ≈ 370 ms, after ≈ 120 ms — 3.1× faster, well under the 1000 ms budget.

## Correctness check beyond the tests

A temporary probe test (run, then removed, not committed) sorted a corpus of 45 values — `İstanbul`,
`ß`, `ﬁ`, `ǅ`/`ǆ`/`Ǆ`, `DŽ`, combining marks in both NFC and NFD, emoji, NUL, spaces, NULL cells —
and compared the order against a reference sort using the old per-comparison Unicode fold: identical.

## Open

- Nothing left in scope. `sort_number_1m` (50 ms) and the other scenarios are unchanged.
- `clone_set_1m` reports `OVER` (2.4–2.5 ms against a 2.0 ms budget) — pre-existing on the base
  commit, measured the same before and after this change, and outside R-20's boundary.

KANBAN-DONE R-20
