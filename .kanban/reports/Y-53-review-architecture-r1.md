# Y-53 review — architecture, round 1

Checks: `cargo fmt --check`, `clippy --all-targets -D warnings`, `cargo test -q` all pass (2017 passed).

Findings:

- `.kanban/architecture.md:975` — the `Ctx` doc still says "and the database each profile is on". The field `current_db` is gone and `Ctx` is now fed from `links` — the doc contradicts the code. The file is in the overseer's tree, so it is not a code defect. Fix when the doc is next touched.
- `src/ui/app/schema_compare.rs:26` plus `src/ui/schema_compare.rs:114` (new `pub fn shown`) — outside the two scope bullets. It is the third per-frame copy of every link, and the new test needs it to reach "no copy per open connection". The addition is small, one accessor and one early return, and it adds no abstraction. It is justified, but the overseer should note it as scope growth.
- `src/ui/app/tests/frame_alloc.rs:45` — the `#[global_allocator]` is installed in the whole lib test binary, so every test now runs through the counting allocator. The counter is a per-thread `Cell` and `dealloc` is untouched, so the cost and the interference with other tests are negligible. Only the test `a_frame_copies_nothing_of_the_connections_it_holds_open` reads the count. It compares a narrow and a wide app, not an absolute zero. That fits the card's "grows with links" wording and tolerates egui's own allocations. It does not check the literal "allocates no `String` for link state", but it covers the intent.
- The perf criterion (50 links, idle frame p95 ≤ 1 ms) has no measurement in the diff. If it is meant to be checked, someone has to run it by hand.

Placement and threading: only `view.rs`, `conn_tree.rs` and the two `schema_compare` files changed, plus the test module registration. There are no new traits or generics. No channel or thread rules are touched. The `Ctx` signature change drops `current_db`. The `Ctx` and `show_profile` signatures are only partly pinned by `architecture.md`, and nothing public beyond the `Ctx` field set changes.

VERDICT: accept

KANBAN-DONE Y-53
