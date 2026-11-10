# N-03 review — code-guidelines, round 1

Scope: `git diff build...HEAD` (`src/conn/config.rs`, `src/ui/connect.rs`).
Checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all green.

Findings: none actionable.

- `Debug` redaction borrows a `&'static str` (`""`/`"***"`): no allocation, no `#[allow]`, field order matches declaration.
- `DbKey` derives and fields match `architecture.md` exactly; every public item has a one-line `///`.
- `read_only: false` additions in `src/ui/connect.rs` are compile fixes only.
- Tests sit in `mod tests`, each with a one-line bug comment; the two Debug tests pin distinct bugs (field shape/redaction vs. empty-password case).

Note, not for this card: the pre-existing `fixture()` in `src/conn/config.rs` (M-05) uses `db.internal`/`app`/`pw` rather than the `example.test`/`sa`/`secret` placeholders the Standards name. This card only adds `read_only: false` to it.

VERDICT: accept
KANBAN-DONE N-03
