# S-11 implement r2

## Changed
- `.github/workflows/release.yml`: x86_64-apple-darwin now on `macos-14` (cross-compile); macos-13 runner retired
- `src/main.rs`: icon decode error is logged (`eprintln!`) instead of silently dropped; `expect` not used (brief forbids it outside tests). Test `embedded_icon_decodes_at_256_px` added.

## Verification
- `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q`: green (new test passes)
- Workflows: actionlint absent; `ruby -ryaml` parse ok

## Open
- none

KANBAN-DONE S-11
