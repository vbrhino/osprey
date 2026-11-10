# Q-07 review — architecture (r2)

r1 finding (NaN/inf break the total order in `sort_by`): fixed. `compare` uses `f64::total_cmp` (sort.rs:93); NaN and infinities have one place, before unparseable text. `non_finite_numbers_have_one_place_in_the_order` covers both directions.

New defects from the fix: none. The diff touches only `src/model/sort.rs` (doc fixes, stronger tie/NULL tests, a pseudo-random million-row bench). `cargo fmt --check`, `clippy -D warnings` and the 9 sort tests pass. The `#[ignore]` million-row check passes in release.

VERDICT: accept

KANBAN-DONE Q-07
