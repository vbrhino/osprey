---
id: N-04
title: T-SQL lexer for the read-only gate
type: build
complexity: standard
depends_on: [N-01]
reviews:
  architecture: accept
  code-guidelines: accept
  functional: accept
  test-coverage: accept
---

## Story

As the read-only gate, I want a T-SQL token stream without comments, where strings and quoted identifiers are single tokens, so that a keyword inside a string or a comment can neither hide nor fake a statement.

## Scope

- `src/sql/lex.rs`: `TokenKind`, `Token`, `LexError`, `tokenize`, tests

## Out of scope

- any rule about what is allowed (N-05)
- `GO` handling (batches are split before)
- changes to `batch.rs`

## Acceptance criteria

- [x] `--` comments run to the end of the line; `/* */` comments nest (`/* a /* b */ c */` is one comment); neither yields a token
- [x] `'it''s'` and `N'x'` are one `String` token each (text includes the quotes and the `N`)
- [x] `[a]]b]` and `"a""b"` are one `QuotedIdent` token each
- [x] `@x` and `@@ROWCOUNT` are `Variable`; `#tmp`, `##g`, `dbo`, `sp_help`, `SELECT` are `Word`
- [x] `42`, `3.14`, `1e5`, `0x1F` are `Number`; `;` is `Semicolon`; every other non-space char is a one-char `Punct`
- [x] an unterminated string, quoted identifier or block comment is an error, not a token
- [x] word characters are Unicode alphanumerics plus `_ # $ @` (after the first char)

## Artifacts

- brief (= plan): `.kanban/briefs/N-04.md`
- design: `.kanban/architecture.md`
- reports: `.kanban/reports/N-04-*.md`

## Log

- 2026-11-10 `1-requirement` — card written from the user's feedback on the first build (Ctrl+Enter, saved connections with keychain secrets and app-enforced read-only, object explorer with favorite tables, per-database query history with favorites).
- 2026-11-10 `2-plan` — brief written by the overseer (plan = brief).
- 2026-11-10 `3-review-plan` — accept: interface fixed in architecture.md, fits local context.
- 2026-11-10 08:08 kanban-flow: implement on local
- 2026-11-10 08:19 kanban-flow: facets accept after 2 round(s) on local; merged; functional review: overseer
- 2026-11-10 09:18 overseer: functional accept — gating reviews accepted; verify green; live suite 22/22 on 127.0.0.1:14330 → 6-done
