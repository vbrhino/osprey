# Review brief S-11 — facet: code-guidelines

You review ONE facet of card S-11. You do not fix anything; you do not commit.

## The card
## Story

As the owner, I want tagged releases built for macOS, Linux and Windows, so that installing is downloading one archive.

## Scope

- `.github/workflows/ci.yml`, `.github/workflows/release.yml`
- `Cargo.toml` `[package]` metadata (description, repository placeholder, keywords, categories, readme); no licence field (the owner decides)
- `src/main.rs`: window title and icon from `assets/icon/icon-256.png` (provided by the overseer)
- `packaging/linux/mssql-ui.desktop`, `packaging/macos/Info.plist`

## Out of scope

- code signing, notarisation, auto-update

## Acceptance criteria

- [ ] `ci.yml`: on push and PR, matrix ubuntu-22.04 / macos-14 / windows-2022: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (Linux installs the GUI build deps: `libxkbcommon-dev libwayland-dev libgl1-mesa-dev libdbus-1-dev pkg-config`)
- [ ] `release.yml`: on tag `v*`, builds release for x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc, aarch64-apple-darwin, x86_64-apple-darwin; packages `mssql-ui-<tag>-<target>.{tar.gz,zip}` (Linux: binary + .desktop + icon; Windows: exe; macOS: `mssql-ui.app` with Info.plist and icon) and attaches them plus `SHA256SUMS` to a GitHub release; pinned action versions
- [ ] both files pass `actionlint` if installed, else a YAML parse check (`python3 -c 'import yaml'` or `ruby -ryaml`) — report which
- [ ] the app window shows the icon (`ViewportBuilder::with_icon`), `cargo build --release` green


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`, against `## Standards` above and the brief's
Standards section. Idiomatic Rust: borrow instead of clone, no needless `String` allocation on hot paths,
`match` over chains of `if let`, no dead code, no `#[allow(..)]` to silence clippy.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
