# S-11 implement r1

## Changed
- `.github/workflows/ci.yml` — matrix ubuntu-22.04/macos-14/windows-2022; fmt, clippy, test; Linux GUI deps
- `.github/workflows/release.yml` — tag `v*`; 4 targets; packages tar.gz (Linux: bin+.desktop+icon) / zip (Windows exe; macOS `.app` with Info.plist + icns via sips/iconutil); `SHA256SUMS`; release job; pinned action versions
- `packaging/linux/mssql-ui.desktop`, `packaging/macos/Info.plist` (`__VERSION__` substituted in CI)
- `Cargo.toml` `[package]`: description, repository (OWNER placeholder), keywords, categories. No `readme` (no README in repo), no licence.
- `src/main.rs`: title + `with_icon` from `assets/icon/icon-256.png` (`eframe::icon_data::from_png_bytes`, no new dep)

## Verification
- `cargo build --release` green; `cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` green
- Workflow check: actionlint not installed; YAML parse via `ruby -ryaml` ok (python yaml missing)

## Open
- macos-13 runner used for x86_64-apple-darwin; swap if GitHub retires it.
- `readme` omitted until a README exists.

KANBAN-DONE S-11
