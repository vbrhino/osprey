# Review brief S-11 — facet: architecture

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

Judge only this card's commits: `git diff build...HEAD`. The card fills the file(s) `architecture.md`
assigns to it and implements the exact public signatures listed there; nothing else changes (no other
module, no `Cargo.toml`, no `lib.rs`/`mod.rs` beyond what the card names). Threading rules hold: the UI
never blocks, the DB thread owns the client, channels are `std::sync::mpsc`. Over-engineering (extra
abstractions, traits, generics nobody needs) is a finding as much as a gap.

## How
- The change is on this branch: `git log --oneline -5`, `git diff main...HEAD`.
- You may run `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`.

## This is a re-review (convergence rule)
Your previous findings are below. Judge ONLY whether they are fixed, and whether the fix introduced a new defect.
Do not raise new findings about code that did not change since then. Unfixed or newly broken = rework; otherwise accept.

# S-11 review — architecture (r1)

Checks: `cargo build --release` green. actionlint not installed; Ruby YAML parse of both workflows OK.

Findings:
- `.github/workflows/release.yml:21-22` — `x86_64-apple-darwin` on `macos-13`; GitHub retired the macos-13 image (Dec 2025), so the job never gets a runner. With `fail-fast: true` it cancels the other targets and `release` never runs: no release at all. Fix: run it on `macos-14` (Rust cross-compiles to x86_64-apple-darwin there; `sips`/`iconutil` work the same), or at least drop the dead runner.
- `src/main.rs:10` — `if let Ok(icon)` silently swallows a decode error of an embedded constant; a broken icon would go unnoticed. Minor: `.expect("embedded icon is valid PNG")` is simpler and fails loudly. Taste, not blocking.

Not findings: no README exists, so omitting `readme` in `Cargo.toml` is right; no licence field as required; threading untouched; no extra abstractions.

VERDICT: rework


## Report
Findings as a short list: file:line — problem — why it matters. Only actionable findings; no praise.
Then one line exactly: `VERDICT: accept` or `VERDICT: rework` (rework only for real defects in this facet, not taste).
