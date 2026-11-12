# F-08 — Plan view: warning badges and estimate skew

You implement card F-08 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/F-08-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Plans (section `DBA tools, diagnostics, editor and grid helpers` of `.kanban/architecture.md`).

## Constraints
- Test servers: SQL Server 127.0.0.1:14330 (sa), Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200 (elastic),
password `Local_Test_9!`. Never use port 1433 (a tunnel to a client's server), 6379 or 9200. Seed data:
`examples/seed_fixtures.rs` (demo_shop, shop:*, shop-*).
- Live and UAT runs: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330 MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379 REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'` to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.

## Boundaries
`src/model/plan.rs`, `src/ui/plan_view.rs`.

## Acceptance criteria
- [ ] a fixture plan for `WHERE varchar_col = N'x'` shows the conversion warning; a list panel names each warning and selects its operator on click
- [ ] skew is flagged only on actual plans
- [ ] live: an actual plan on 14330 with an implicit conversion shows the badge

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# F-08 review — architecture (r1)

Scope held: only `src/model/plan.rs`, `src/ui/plan_view.rs`, `tests/live.rs`. No new public items; `show_plan`/`cost_share`/`parse_showplan` signatures unchanged. No Cargo/lib/mod edits. fmt, clippy `-D warnings`, `cargo test -q` green. No threading concerns (pure UI/parse code).

Findings:
- src/ui/plan_view.rs:~150 (`show_node`) — `response.response.scroll_to_me(None)` runs every frame while an operator is selected — the user cannot scroll away from the selected operator in the enclosing scroll area; the view snaps back until another selection is made. Scroll only on the frame the list entry was clicked (e.g. return the click and scroll once, or clear a "pending scroll" flag in the temp data).
- src/ui/plan_view.rs:~32 — selection key is `("plan-selection", plan.statement)`: two statements with identical text in one batch share a selection. Minor; key on the plan's position instead if cheap. Not a blocker.
- src/model/plan.rs:~113 — plan-level warnings (`PlanAffectingConvert`, `MemoryGrantWarning`, `ColumnsWithNoStatistics`) are attached to the first root; the list then names the first operator for them, which is imprecise but the only operator-less home without a new field (architecture fixes `Plan`'s shape). Acceptable; documented in the doc comment.




### test-coverage
# F-08 review — test-coverage (r1)

Ran `cargo test -q`: green.

## Findings

1. src/ui/plan_view.rs:239-262 (`skew`, `skew_text`) — no test reaches the arithmetic or the wording. The only skew test (`skew_is_flagged_on_actual_plans_only`) uses one case, actual > estimate, 10 → 1000, and checks the text "estimate off 100×". Never exercised:
   - the overestimate branch (actual < estimate, e.g. est 1000 / actual 10). Swapping `high`/`low`, or dropping the `actual > estimated` test, would print "off 0×" or "off 1×" and no test fails.
   - the zero side (est 0 / actual 5 gives "estimate off, one side is zero rows"). Replacing `INFINITY` with a finite value, or a divide-by-zero, goes unnoticed.
   - rounding (`{:.0}`) of a non-integer factor.
   Add a pure unit test on `skew`/`skew_text` for the underestimate, overestimate and zero cases.

2. src/ui/plan_view.rs:49-78 vs `show_node` — the click test only uses two flat roots without children. `findings()` and `show_node` each number operators depth-first with their own counter, and the test never checks that the two agree for a nested tree or several roots. A divergence (e.g. one counting children before the parent, or a collapsed header skipping the increment) would select the wrong operator, and no test would catch it. Add a test: a warning on a grandchild, click its entry, assert that exact operator is highlighted and its parent and sibling are not.

3. src/model/plan.rs:732 — the plan-level warning test covers one case. Untested:
   - a root that already has its own operator warnings. `extend` must keep them, and a regression to `=` assignment passes today.
   - two statements in one batch, each getting its own plan-level warnings on its own first root.
   - the other plan-level names from the card (`MemoryGrantWarning`, `ColumnsWithNoStatistics`), though the parsing is generic.
   A statement with a `QueryPlan` warning but no `RelOp` silently drops the warning. This is untested and undocumented.

4. src/ui/plan_view.rs:515 (existing test, now load-bearing) — the card says skew is flagged at "≥ 10×", but `rows_are_off` is strict (`>`) and `rows_are_red_only_past_ten_times_the_estimate` pins exactly 10× as NOT flagged. The new skew flag inherits that. No skew-specific boundary test exists, and the card/test conflict is not recorded. Either pin the boundary for the flag/list explicitly or have the overseer confirm that strict is intended.

5. src/ui/plan_view.rs (`skew_is_flagged_on_actual_plans_only`) — the "once in list, once on operator" count of 2 is satisfied by any two runs containing the string. It does not tell the list entry from the operator-line suffix. Low value; assert the list text `"{WARNING} estimate off 100× — Index Seek"` explicitly.

6. tests/live.rs:1830 — the live test asserts that the parser output carries `PlanAffectingConvert`. It does not exercise the view, which is acceptable under the `show*` exemption. It also passes whether the warning sits on the operator or is lifted from plan level, so it does not guard the lift by itself. Fine, no action.

## Covered
- Fixture for `varchar_col = N'x'` is listed with the warning and operator name.
- Click selects the named operator and not the other (flat case).
- Skew is absent on estimated plans.
- Plan-level warnings go on the first root only.




