# T-02 review — test-coverage (r1)

Ran `cargo test -q`: 1227 passed, 0 failed. Findings:

1. src/ui/complete.rs:~503 (`ascii_class`) — no test hits the new ASCII fast path's edge cases: needle longer than name (`checked_sub` → None), empty needle, uppercase needle vs lowercase name (needle lowercased only in `Needle::new`), non-ASCII name with ASCII needle (must fall back to `matches_at`). An off-by-one in `1..=last`, or dropping `to_ascii_lowercase` on the needle, would pass the suite. Existing tests cover only "ord" (lowercase) and the new `x_ab` tail match. Add a table-driven test over `complete` (or `match_class` directly) with: `AB` vs `ab_2`, needle longer than name, name `Ünder_ab`/`café` with needle `ab`/`caf`.
2. src/ui/complete.rs:~535 (`fold` non-ASCII branch) and `Needle.ascii = None` path — no catalog name or typed word with non-ASCII chars is completed anywhere in the tests (`café` only sits in a string literal). The slow path kept for non-ASCII is untested after the refactor; a bug splitting the two paths (e.g. ASCII needle folded as non-ASCII) would go unnoticed. Add a test with `É`-named object and `é`/`É` filter.
3. src/ui/complete.rs:1145 — early-stop test covers only the `Trigger::Objects`-less `FROM` case with schema `dbo`. Not covered: (a) `schema.name` label prefix counted as class 0 toward `limit` (e.g. filter `sal` → `sales.lines`); (b) `Some(schema)` branch with the `eq_ignore_ascii_case` skip before the stop; (c) the `None` branch where `matches` already holds class-0 column matches when `objects_in` starts (initial `prefixes` count) — a bug there drops or reorders candidates and passes. Add cases for (a)–(c).
4. examples/perf_core.rs:200 — acceptance criterion is p95 ≤ 1.5 ms, but `is_over` gates on the **median**; `budget_ms: 1.5` is therefore not enforced against p95. A p95 regression to e.g. 5 ms with median 0.5 ms would pass the gate. The only automated check of the 20k criterion also lives in an example, not `cargo test`; the in-tree perf test (`a_thousand_objects…`, line ~1163) is `#[ignore]` and 1 000 objects. Gate `complete_20k` on p95 (or add an ignored 20k test asserting p95).
5. examples/perf_core.rs:~296 — the sanity check only asserts `got` is non-empty; it does not check that the tails hit the intended trigger (keyword / table / column). If `o.col` stopped resolving the alias it would still return keywords/objects and time a different path. Assert candidate kind or count (`limit` reached) per tail.

VERDICT: rework

KANBAN-DONE T-02
