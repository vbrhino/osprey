# Review brief R-03 — facet: test-coverage

You review ONE facet of card R-03. You do not fix anything; you do not commit.

## The card
## Story

As a tester, I want to start the real app on a store and keychain of my choosing, so that UI tests never touch the user's store or OS keychain.

## Scope

- `src/ui/app.rs`: `Keychain` public with public fields, `App::with_env`, `App::new` delegates to it

## Out of scope

- UAT tests (R-08)
- any behaviour change

## Acceptance criteria

- [ ] `pub struct Keychain` with the three public `fn` fields of the architecture; `Default` is the OS keychain as today
- [ ] `pub fn with_env(ctx: &egui::Context, store: Store, keychain: Keychain) -> App` installs the theme, spawns the same threads `App::new` spawns (repaint on `ctx`), uses `store` and `keychain`
- [ ] `App::new(cc)` is `with_env(&cc.egui_ctx, <default store>, Keychain::default())` plus today's handling of a store that fails to open (keep that path; `with_env` takes an opened `Store`)
- [ ] a test (egui_kittest `Harness::builder().build_eframe(|cc| App::with_env(&cc.egui_ctx, Store::open_in_memory()?, keychain))`) with a keychain whose functions panic shows the startup screen (a `Run` button exists) without calling the keychain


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

# R-03 review — test-coverage (r1)

Ran: `cargo test -q with_env` → 1 passed.

Findings:

- src/ui/app/tests/env.rs:19-33 — the test cannot fail if `with_env` ignores its `keychain` argument (e.g. `Self::start(ctx, Some(store), None, Keychain::default())`). The keychain is read only in `open_connection` (connection.rs:141) and written/deleted on profile save/delete; startup touches none of them. A panicking keychain is therefore never called either way, so the "uses `keychain`" criterion is untested. Why it matters: the whole point of the seam is that UI tests never reach the OS keychain; that regression would ship green. Fix: after the startup assert, drive one keychain path (e.g. open a seeded stored profile or save a password) and assert the injected fn ran (static counter / fake keychain recording), or at least assert `app.keychain.password == panics_password` via a harness-side check.
- src/ui/app/tests/env.rs:30-33 — nothing shows `store` is the one passed in. If `with_env` opened `Store::open_default` instead, the test would still show a `Run` button (and would touch the user's real store). Seed the in-memory store with a profile/history row and assert it appears (or a profile list label), so the "uses `store`" criterion fails when broken.
- src/ui/app/tests/env.rs:32 — `harness.run_steps(5)` then `get_by_label("Run")`: "Run" is also a plausible substring/duplicate label; `get_by_label` panics on multiple matches. Acceptable, but only the startup screen is asserted; no assertion that the store-open-failure banner is absent. Minor.
- No test for the repaint wiring (criterion: "repaint on `ctx`") or that the theme is installed by `with_env`. Low risk, but `start` is now the only place that does both; a regression dropping `theme::install` would go unnoticed. Optional: assert `ctx.style()` matches the theme after build.
- No test for `Keychain::default()` being the OS keychain, nor for `App::new`'s failed-store path still reaching `with_worker` with `store_error` (pre-existing tests via `app_on_workers(None, Some(..))` bypass `start`/`open_store`). The `new` → `start` refactor of that path is uncovered. Existing `open_store` tests, if any, cover only the helper.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
