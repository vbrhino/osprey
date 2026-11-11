# R-03 review — architecture (round 1)

Checked: `git diff build...HEAD` (3 files: `src/ui/app.rs`, `src/ui/app/tests/env.rs`, `src/ui/app/tests/mod.rs`); `cargo fmt --check` ok; `cargo clippy --all-targets -- -D warnings` clean; `cargo test --lib with_env` passes.

Conformance with `.kanban/architecture.md` (test seam, ~l.1079):
- `pub struct Keychain` with three `pub fn` fields, matching types; `Default` unchanged (OS keychain).
- `pub fn with_env(ctx: &egui::Context, store: Store, keychain: Keychain) -> Self` — exact signature.
- Only `src/ui/app.rs` plus its tests change; no `Cargo.toml`, `lib.rs` or `mod.rs` edits. `ui::app` and `store::secrets` were already public, so `SecretError` in the public fields is reachable.
- `App::new` keeps the store-open-failure path (`open_store`) and delegates to the shared private `start`. `with_env` passes `Some(store), None`. Theme install and the worker, kv and AI threads (repaint on `ctx`) are identical on both paths. No new threads or channels, so the threading rules hold.
- Private `with_worker` takes `keychain` as a parameter, which drops the post-construction `app.keychain = ...` patching in the test helpers. No behaviour change.

Findings:
- none blocking.
- (nit, no action needed) `src/ui/app.rs` `start` takes `Option<Store>` plus `Option<String>`. This is the smallest way to keep the `App::new` failure path, so no extra abstraction is needed.

Note: my first test run used a stale build and did not list the new `env` test. After touching the files it was listed and passed. This is a shared target dir, not a defect in the card.

VERDICT: accept

KANBAN-DONE R-03
