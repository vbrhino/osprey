# S-11 review — architecture (r1)

Checks: `cargo build --release` green. actionlint not installed; Ruby YAML parse of both workflows OK.

Findings:
- `.github/workflows/release.yml:21-22` — `x86_64-apple-darwin` on `macos-13`; GitHub retired the macos-13 image (Dec 2025), so the job never gets a runner. With `fail-fast: true` it cancels the other targets and `release` never runs: no release at all. Fix: run it on `macos-14` (Rust cross-compiles to x86_64-apple-darwin there; `sips`/`iconutil` work the same), or at least drop the dead runner.
- `src/main.rs:10` — `if let Ok(icon)` silently swallows a decode error of an embedded constant; a broken icon would go unnoticed. Minor: `.expect("embedded icon is valid PNG")` is simpler and fails loudly. Taste, not blocking.

Not findings: no README exists, so omitting `readme` in `Cargo.toml` is right; no licence field as required; threading untouched; no extra abstractions.

VERDICT: rework

KANBAN-DONE S-11
