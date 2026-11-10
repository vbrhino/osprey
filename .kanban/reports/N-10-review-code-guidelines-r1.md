# N-10 review — code-guidelines, round 1

Scope: `git diff build...HEAD` → `src/store/db.rs` only. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` all clean (125 lib tests pass).

Findings (none blocking):

- `src/store/db.rs:121-123` — the newer-schema refusal goes through `StoreError::Io(io::Error::other(..))`, so it prints as `store: store was written by a newer mssql-ui` (doubled `store:`) and gives neither the file's version nor the build's. The `architecture.md` enum fixes the variants, so `Io` is the allowed carrier; dropping the inner `store ` and adding the versions (`"written by a newer mssql-ui (schema {version}, this build knows {})"`) makes the error clearer at no cost.
- `src/store/db.rs:120-127` — two `if`s comparing `version` with `MIGRATIONS.len()` (`>` then `==`). A `match version.cmp(&MIGRATIONS.len())` with `Greater`/`Equal`/`Less` arms says the same thing in one place. Style only.
- `src/store/db.rs` tests (`:186`, `:209`, `:236`, `:262`, `:288`, `:308`) — every test comment runs two lines; README Standards ask for "a one-line comment above it". Trim each to one line.
- `src/store/db.rs:165` — `TempPath::clean` builds the `-wal`/`-shm` siblings through `format!("{}..", self.0.display())`, which is lossy for non-UTF-8 paths. Test-only and the temp path is ASCII, so harmless; `let mut p = self.0.clone().into_os_string(); p.push(suffix);` would be exact.

No clones, no `unwrap`/`expect` outside tests, no `#[allow]`, no dead code, all public items carry a `///` doc.

VERDICT: accept
KANBAN-DONE N-10
