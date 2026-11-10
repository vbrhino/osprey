# Q-11 review — architecture, round 1

Checked: `git diff build...HEAD` touches only `src/ui/filter_bar.rs` and the `pub mod filter_bar;` line in `src/ui/mod.rs`. No Cargo.toml/lib.rs change. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass.

- Public surface matches architecture.md:872-875 exactly (`FilterBarAction { Apply, Remove(usize), Clear }`, `show_filter_bar(ui, &mut [Filter], Option<usize>) -> Option<FilterBarAction>`). `operators(kind)` is an extra pub fn, but the card requires a tested pure function; acceptable.
- No threading concerns: pure UI, no channels, no blocking.
- No over-engineering: consts, two small private helpers, no traits or generics.

No actionable findings.

VERDICT: accept

KANBAN-DONE Q-11
