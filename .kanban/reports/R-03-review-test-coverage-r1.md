# R-03 review — test-coverage (r1)

Ran: `cargo test -q with_env` → 1 passed.

Findings:

- src/ui/app/tests/env.rs:19-33 — the test cannot fail if `with_env` ignores its `keychain` argument (e.g. `Self::start(ctx, Some(store), None, Keychain::default())`). The keychain is read only in `open_connection` (connection.rs:141) and written/deleted on profile save/delete; startup touches none of them. A panicking keychain is therefore never called either way, so the "uses `keychain`" criterion is untested. Why it matters: the whole point of the seam is that UI tests never reach the OS keychain; that regression would ship green. Fix: after the startup assert, drive one keychain path (e.g. open a seeded stored profile or save a password) and assert the injected fn ran (static counter / fake keychain recording), or at least assert `app.keychain.password == panics_password` via a harness-side check.
- src/ui/app/tests/env.rs:30-33 — nothing shows `store` is the one passed in. If `with_env` opened `Store::open_default` instead, the test would still show a `Run` button (and would touch the user's real store). Seed the in-memory store with a profile/history row and assert it appears (or a profile list label), so the "uses `store`" criterion fails when broken.
- src/ui/app/tests/env.rs:32 — `harness.run_steps(5)` then `get_by_label("Run")`: "Run" is also a plausible substring/duplicate label; `get_by_label` panics on multiple matches. Acceptable, but only the startup screen is asserted; no assertion that the store-open-failure banner is absent. Minor.
- No test for the repaint wiring (criterion: "repaint on `ctx`") or that the theme is installed by `with_env`. Low risk, but `start` is now the only place that does both; a regression dropping `theme::install` would go unnoticed. Optional: assert `ctx.style()` matches the theme after build.
- No test for `Keychain::default()` being the OS keychain, nor for `App::new`'s failed-store path still reaching `with_worker` with `store_error` (pre-existing tests via `app_on_workers(None, Some(..))` bypass `start`/`open_store`). The `new` → `start` refactor of that path is uncovered. Existing `open_store` tests, if any, cover only the helper.

VERDICT: rework

KANBAN-DONE R-03
