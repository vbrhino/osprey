---
id: S-11
title: Release and CI workflows, app metadata and icon
type: build
complexity: standard
depends_on: []
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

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

- [x] `ci.yml`: on push and PR, matrix ubuntu-22.04 / macos-14 / windows-2022: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (Linux installs the GUI build deps: `libxkbcommon-dev libwayland-dev libgl1-mesa-dev libdbus-1-dev pkg-config`)
- [x] `release.yml`: on tag `v*`, builds release for x86_64-unknown-linux-gnu, x86_64-pc-windows-msvc, aarch64-apple-darwin, x86_64-apple-darwin; packages `mssql-ui-<tag>-<target>.{tar.gz,zip}` (Linux: binary + .desktop + icon; Windows: exe; macOS: `mssql-ui.app` with Info.plist and icon) and attaches them plus `SHA256SUMS` to a GitHub release; pinned action versions
- [x] both files pass `actionlint` if installed, else a YAML parse check (`python3 -c 'import yaml'` or `ruby -ryaml`) — report which
- [x] the app window shows the icon (`ViewportBuilder::with_icon`), `cargo build --release` green

## Artifacts

- brief (= plan): `.kanban/briefs/S-11.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-11-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:00 kanban-flow: implement on sonnet
- 2026-11-11 22:05 kanban-flow: facets accept after 2 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
