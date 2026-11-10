# P-25 review — architecture (r1)

Scope checked: `git diff build...HEAD` touches only `src/ai/context.rs` (1 commit, d2a7101). No `Cargo.toml`, `lib.rs` or `mod.rs` change. `AiContext`, `ResultSummary`, `ContextInput`, `build`, `AiContext::render` match `architecture.md` field for field and signature for signature. Pure functions: no threads, no channels, no DB or UI access. Reuses `sql::lex::tokenize`, `db::catalog::quote_ident`, `Environment::label`. `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` green (352 passed; 20 in `ai::context`).

## Findings

- src/ai/context.rs:21-209 — 185-line T-SQL reserved-word table lives in `ai/context.rs`. — `ui/complete.rs` (P-15, keyword candidates) and any future lexer consumer will need the same list; a second copy will drift. Not fixable inside this card's one-file scope; non-blocking. Overseer follow-up: move it to `sql/` (e.g. `sql::lex::is_reserved`) when P-15 lands, and have both callers use it.
- src/ai/context.rs:270 — `## Database` is only written when `database` or `environment` is set, so `read_only: true` with neither present is silently dropped from the context. — The read-only state is a data-boundary fact the AI should always get (architecture: "the context always holds … environment"); in practice the app always has a `DbKey` when connected, so non-blocking. Cheap fix: emit the section whenever `read_only` is true too.

No over-engineering: the private `Name`/`Reference` helpers are the minimum to carry the quoted flag and optional schema; no traits or generics.

VERDICT: accept
KANBAN-DONE P-25
