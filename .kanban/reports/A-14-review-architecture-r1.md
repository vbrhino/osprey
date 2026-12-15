# A-14 review — architecture (r1)

Scope checked: `git diff build...HEAD` (1 commit, bcf040e, 8 files, test-only literals).

- Pure string renames inside `#[cfg(test)]` code. No signatures, modules, `Cargo.toml`, `lib.rs`/`mod.rs`, threading or channel changes. No new abstractions.
- AC1: `git grep -il '<client>\|<system>\|<owner>\|/Users/' -- src tests examples assets Cargo.toml` is empty.
- AC2: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all green (1054 passed in lib).
- AI runner unix gating already in place (`src/ai/runner.rs:426` `#[cfg(all(test, unix))]`); `examples/` had no matches.

Findings:
- src/ui/conn_tree.rs, src/ui/profiles.rs, src/ui/app/tests/*.rs — profile name is `example`, card scope says `Shop` — cosmetic deviation only; no behaviour or AC impact. Not a defect.

VERDICT: accept
KANBAN-DONE A-14
