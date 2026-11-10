# P-03 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (0d7d6ec): `src/store/profiles.rs`, `src/ui/profiles.rs`, `src/ui/app.rs` (struct-literal compile fix only).

Checks: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, `cargo test -q` 253 passed / 0 failed.

## Findings

- `src/ui/profiles.rs:626-627` — the comment above `new_starts_read_only_on_the_local_port` grew to two lines — the Standards require a one-line comment naming the bug. Fold it into one line, e.g. `// read_only off, ConnConfig::default() ports, or the AI flag on at start leaks a half-filled profile.`
- `src/ui/profiles.rs:693-694` — same rule: the comment above `the_form_toggles_the_local_only_flag_into_the_saved_profile` takes two lines. Shorten it to one, e.g. `// A checkbox bound to a copy the save never reads keeps sending a sensitive schema to the cloud.`

There are no other findings. The new public field `Profile::ai_local_only` has its `///` doc. The diff adds no `unwrap`/`expect` outside tests, no `#[allow]`, no clone or allocation on a hot path and no dead code. The SQL column, the `params!` entry and the `row.get(11)` index line up with the v2 schema column (`src/store/db.rs:90`).

Both findings are cosmetic: the wording breaks a written rule but causes no defect.

VERDICT: accept
KANBAN-DONE P-03
