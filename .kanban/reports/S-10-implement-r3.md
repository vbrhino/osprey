# S-10 implement — round 3

## Finding: `egui::Id::unique(MODAL)` mints a new id every frame
Not a defect; no code change.

- egui 0.37 (`~/.cargo/registry/src/*/egui-0.37.0/src/id.rs:91`): `Id::unique(source)` hashes `source`
  with fixed seeds (`RandomState::with_seeds(1, 2, 3, 4)`), so `Id::unique("password-prompt")` is the same
  id every frame. The const doc "so its state survives across frames" is true.
- The debug-only source map (`id_source::insert_root`, `id.rs:238`) returns early when the id is already
  present, so memory does not grow per frame.
- `Id::new` is `#[deprecated]` in 0.37 ("Use `Id::unique` ..."): switching to it fails
  `cargo clippy -- -D warnings` (`-D deprecated`). Tried and reverted.

## Files changed
None. No commit this round (nothing to commit).

## Verification
`cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`
- fmt: clean
- clippy: clean
- test: 1042 passed, 0 failed, 5 ignored (lib); all other suites green

## Open
None.

KANBAN-DONE S-10
