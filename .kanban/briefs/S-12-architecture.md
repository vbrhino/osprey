# Review brief S-12 — facet: architecture

You review ONE facet of card S-12. You do not fix anything; you do not commit.

## The card
## Story

As a new user, I want one command to install the app on macOS, Linux, WSL or Windows, so that trying it takes a minute.

## Scope

- `install.sh`, `install.ps1`, `README.md`

## Out of scope

- publishing anything

## Acceptance criteria

- [ ] `install.sh`: needs `MSSQL_UI_REPO=owner/name` (clear error otherwise); detects macOS arm64/x86_64 and Linux x86_64; downloads the latest release archive and `SHA256SUMS` with curl, verifies the checksum, installs to `~/Applications` (macOS, removes the quarantine attribute and says so) or `~/.local/bin` + `~/.local/share/applications` (Linux/WSL); no sudo; `shellcheck` clean if installed
- [ ] `install.ps1`: same for Windows x86_64 into `%LOCALAPPDATA%\Programs\mssql-ui` with a Start-menu shortcut; no admin rights; checksum verified
- [ ] `README.md`: what the app is (engines, read-only gate, keychain), install (both scripts, manual download), WSL notes (WSLg, Secret Service or session passwords), build from source (`cargo build --release`, Linux packages), test suites (unit, live, UAT, perf with their env vars), no client names or real hosts
- [ ] a dry run of `install.sh` against a local file URL (`MSSQL_UI_BASE_URL` override for tests) installs into a temp HOME (report the transcript)


## What to judge (only this facet)

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
