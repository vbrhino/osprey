# N-11 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (only `src/store/profiles.rs`). `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test -q` are clean (163 passed). The public signatures match `.kanban/architecture.md`. No `unwrap`/`expect` outside tests, no `#[allow]`, no dead code, no new dependency, and every public item has a `///` doc.

## Findings (minor, none blocking)

- `src/store/profiles.rs:376` — the test comment says `as u16` "panics on -1". `as` never panics: -1 wraps to 65535. The danger in the code this test guards is a wrapped port, or (with `row.get::<_, u16>`) one bad row failing the whole `profiles()` call. Fix the comment so it names the bug the test really catches (README: "every test catches a plausible bug, named in a one-line comment").
- `src/store/profiles.rs:79-80` — the comment says the environment order "cannot come from SQL". It can, with `ORDER BY folder, CASE environment … END, name`. Sorting in Rust is still the better choice, because an unknown label then sorts as Production, as it loads. Reword the comment to give that real reason.
- `src/store/profiles.rs:128` — `row.get::<_, String>(3)` allocates a `String` only to parse it. `row.get_ref(3)?.as_str()?` borrows instead. This is off the hot path, so it is optional ("borrow instead of clone").

VERDICT: accept
KANBAN-DONE N-11
