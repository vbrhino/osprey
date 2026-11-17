# Y-53 — No allocation per link per frame

You implement card Y-53 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-53-*.md`. Nothing else on the
board concerns you.

## Goal
Finding 4 of `~/Agent/ce/mssql-ui/perf-round.md`: `src/ui/app/view.rs:880-888, 937, 667-678`.

- Measure with `examples/perf_load.rs` (merged by Y-58; until then copy the scenario you need from the
  Y-48 worktree `~/Work/.worktrees/mssql-ui/Y-48/examples/perf_load.rs`). Release: `cargo run --release --example ...`.

## Boundaries
`src/ui/app/view.rs`, `src/ui/conn_tree.rs` (signature only), tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.


## Rework round 2: fix these review findings (your code is on this branch)

### test-coverage
# Y-53 review — test-coverage (r1)

Mutation run in a scratch copy of HEAD, project files untouched.

## Findings

1. src/ui/app/tests/frame_alloc.rs:128 — the test is differential (20 vs 22 links, `assert_eq!(wide, narrow)`), so it only catches costs that grow with the number of links. The bar clone of `server`/`database` happens once per frame for the one active link, in both apps, so it cancels out. Mutation: re-adding `.to_owned()` on `server` in `view.rs` (bar) leaves the test green. The file's own comment claims it catches "the server and database of the open one into the bar", and AC1 scope bullet 2 (the bar borrows) has no failing test. Fix: also assert an absolute bound, or compare an app with one link against 20 and add a per-frame ceiling. Alternatively, count at the clone sites.

2. src/ui/app/tests/frame_alloc.rs:70-95 — the 20 listed links are in both apps, so a per-listed-link clone inside `show_profile` (e.g. `current` turned back into an owned `String`) is equal in both and not detected. Only the 2 hidden links separate the apps, and the hidden links never reach `show_profile` (filtered out). The `show_panels` HashMap and `show_schema_compare` regressions are caught (those run for all links). The tree half of the scope is therefore guarded by accident, not by design.

3. AC2 says "10 frames with 20 links allocates no String for link state". The test asserts no absolute number. A 0-vs-0 pass and a 500-vs-500 pass are indistinguishable. The criterion's absolute claim is not tested. At minimum assert `narrow` ≤ a pinned constant, or per-link slope ≈ 0 with a baseline comparison against 1 link.

4. src/ui/app/tests/frame_alloc.rs:44 — `unsafe impl GlobalAlloc` with a `#[global_allocator]` replaces the allocator for the whole test binary, so every other test pays the thread-local count. Harmless but not scoped. `realloc` is not overridden: the default calls `alloc`, so it is counted, fine. No finding beyond noting that harness/egui allocations on the same thread are in the number. This is what makes an absolute assertion (3) brittle, so prefer the differential with a 1-link baseline.

5. The `shown()` early return in `show_schema_compare` (src/ui/app/schema_compare.rs, src/ui/schema_compare.rs `shown`) has no direct test that an open compare window still draws and still sends its reads. The existing schema-compare tests may cover it. Not checked for a test that opens the window through `App`. Low risk.

6. `CONFIRM_WRITES_ON/OFF` replaced `confirm_writes_label`. Is the old label test (if any) gone, and is the "on"/"off" selection tested? The branch is trivial and inside `show*`. Exempt.

7. The perf AC ("50 links open, idle frame p95 ≤ 1 ms") has no test or benchmark in the diff. It is a measured criterion. If the card accepts a manual measurement, it must be recorded elsewhere. Otherwise missing.




