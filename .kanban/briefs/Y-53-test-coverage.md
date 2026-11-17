# Review brief Y-53 — facet: test-coverage

You review ONE facet of card Y-53. You do not fix anything; you do not commit.

## The card
## Story

As a user with many connections open, I want the frame cost not to grow with string copies per link, so that twenty links feel like one.

## Scope

- `show_panels` hands the trees borrowed `&str` database names instead of a per-frame `HashMap<i64, String>`
- the connection bar borrows server and database names instead of cloning them per frame

## Out of scope

- worker threads

## Acceptance criteria

- [ ] perf: 50 links open, idle frame p95 ≤ 1 ms
- [ ] test: drawing 10 frames with 20 links allocates no `String` for link state (a counting allocator in the test, or a debug counter on the clone sites)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. For every acceptance criterion and its edge
cases: is there a test that would FAIL if that behaviour broke? Missing = finding. For every test: which
plausible bug would it catch? A test that catches none (restates the implementation, asserts trivia,
tests a private helper, duplicates another test's bug) is a finding just like a missing one. UI drawing
code (`show*`) is exempt; its pure helpers are not.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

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

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
