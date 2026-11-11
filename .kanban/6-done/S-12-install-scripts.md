---
id: S-12
title: Install scripts and README
type: build
complexity: standard
depends_on: [S-11]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As a new user, I want one command to install the app on macOS, Linux, WSL or Windows, so that trying it takes a minute.

## Scope

- `install.sh`, `install.ps1`, `README.md`

## Out of scope

- publishing anything

## Acceptance criteria

- [x] `install.sh`: needs `MSSQL_UI_REPO=owner/name` (clear error otherwise); detects macOS arm64/x86_64 and Linux x86_64; downloads the latest release archive and `SHA256SUMS` with curl, verifies the checksum, installs to `~/Applications` (macOS, removes the quarantine attribute and says so) or `~/.local/bin` + `~/.local/share/applications` (Linux/WSL); no sudo; `shellcheck` clean if installed
- [x] `install.ps1`: same for Windows x86_64 into `%LOCALAPPDATA%\Programs\mssql-ui` with a Start-menu shortcut; no admin rights; checksum verified
- [x] `README.md`: what the app is (engines, read-only gate, keychain), install (both scripts, manual download), WSL notes (WSLg, Secret Service or session passwords), build from source (`cargo build --release`, Linux packages), test suites (unit, live, UAT, perf with their env vars), no client names or real hosts
- [x] a dry run of `install.sh` against a local file URL (`MSSQL_UI_BASE_URL` override for tests) installs into a temp HOME (report the transcript)

## Artifacts

- brief (= plan): `.kanban/briefs/S-12.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/S-12-*.md`

## Log

- 2026-11-11 `1-requirement` — card written from the owner's request of 2026-11-11 evening (dummy-proof Elasticsearch search, server health, easy install).
- 2026-11-11 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-11 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-11 22:05 kanban-flow: implement on sonnet
- 2026-11-11 22:10 kanban-flow: facets accept after 1 round(s) on sonnet; merged; functional review: overseer
- 2026-11-11 22:31 overseer: functional accept — round S verified at Merge S-10: live SQL 47, Redis 17, ES 7, UAT 10 green; UAT screenshots show chips → DSL → 2 hits and the health popup → 6-done
