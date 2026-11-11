# R-03 — Test seam: App::with_env

You implement card R-03 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/R-03-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
A public constructor the UI test harness can use: the app on a given `Store` and `Keychain`.

## Constraints
- `src/ui/app.rs` is the struct, constructors, `drain_events` and `impl eframe::App`; methods live in
  `src/ui/app/{connection,panels,run,view,export,ai,sort}.rs` by concern, tests in `src/ui/app/tests/*.rs`.
  New methods go to the file of their concern; keep `app.rs` from growing.
- Today `struct Keychain` (private, `src/ui/app.rs` ~line 45) and `with_worker(...)` exist. Keep `with_worker`
  for the unit tests; `with_env` builds the spawners like `App::new` does and calls `with_worker` (or the
  internal constructor it uses) with the keychain.
- egui_kittest example that works on this machine:
```rust
let mut harness = egui_kittest::Harness::builder()
    .with_size(egui::vec2(1200.0, 800.0))
    .build_eframe(|cc| App::with_env(&cc.egui_ctx, store, keychain));
harness.run_steps(5);
harness.get_by_label("Run");   // panics when missing
```
  API source: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/egui_kittest-0.37.0/src/`.

## Boundaries
`src/ui/app.rs`, `src/ui/app/tests/*` (the new test). No other behaviour.

## Acceptance criteria
- [ ] `pub struct Keychain` with the three public `fn` fields of the architecture; `Default` is the OS keychain as today
- [ ] `pub fn with_env(ctx: &egui::Context, store: Store, keychain: Keychain) -> App` installs the theme, spawns the same threads `App::new` spawns (repaint on `ctx`), uses `store` and `keychain`
- [ ] `App::new(cc)` is `with_env(&cc.egui_ctx, <default store>, Keychain::default())` plus today's handling of a store that fails to open (keep that path; `with_env` takes an opened `Store`)
- [ ] a test (egui_kittest `Harness::builder().build_eframe(|cc| App::with_env(&cc.egui_ctx, Store::open_in_memory()?, keychain))`) with a keychain whose functions panic shows the startup screen (a `Run` button exists) without calling the keychain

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

### test-coverage
# R-03 review — test-coverage (r1)

Ran: `cargo test -q with_env` → 1 passed.

Findings:

- src/ui/app/tests/env.rs:19-33 — the test cannot fail if `with_env` ignores its `keychain` argument (e.g. `Self::start(ctx, Some(store), None, Keychain::default())`). The keychain is read only in `open_connection` (connection.rs:141) and written/deleted on profile save/delete; startup touches none of them. A panicking keychain is therefore never called either way, so the "uses `keychain`" criterion is untested. Why it matters: the whole point of the seam is that UI tests never reach the OS keychain; that regression would ship green. Fix: after the startup assert, drive one keychain path (e.g. open a seeded stored profile or save a password) and assert the injected fn ran (static counter / fake keychain recording), or at least assert `app.keychain.password == panics_password` via a harness-side check.
- src/ui/app/tests/env.rs:30-33 — nothing shows `store` is the one passed in. If `with_env` opened `Store::open_default` instead, the test would still show a `Run` button (and would touch the user's real store). Seed the in-memory store with a profile/history row and assert it appears (or a profile list label), so the "uses `store`" criterion fails when broken.
- src/ui/app/tests/env.rs:32 — `harness.run_steps(5)` then `get_by_label("Run")`: "Run" is also a plausible substring/duplicate label; `get_by_label` panics on multiple matches. Acceptable, but only the startup screen is asserted; no assertion that the store-open-failure banner is absent. Minor.
- No test for the repaint wiring (criterion: "repaint on `ctx`") or that the theme is installed by `with_env`. Low risk, but `start` is now the only place that does both; a regression dropping `theme::install` would go unnoticed. Optional: assert `ctx.style()` matches the theme after build.
- No test for `Keychain::default()` being the OS keychain, nor for `App::new`'s failed-store path still reaching `with_worker` with `store_error` (pre-existing tests via `app_on_workers(None, Some(..))` bypass `start`/`open_store`). The `new` → `start` refactor of that path is uncovered. Existing `open_store` tests, if any, cover only the helper.




