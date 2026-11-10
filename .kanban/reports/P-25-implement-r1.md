# P-25 implement r1

## Changed

- `src/ai/context.rs` (only file, +895): `AiContext`, `ResultSummary`, `ContextInput`, `build`,
  `AiContext::render` exactly as in `.kanban/architecture.md`; no public item beyond them.
  - `build`: tables = catalog objects named in the SQL, matched on `sql::lex` tokens — `[s].[t]`,
    `s.t`, bare `t` against every schema with `dbo` first; every adjacent pair of a longer `.`-chain,
    so `dbo.orders.id` still names `orders`; quoted names unquoted (`]]` → `]`, `""` → `"`);
    case-insensitive; deduplicated; at most 30.
  - result: `None` unless `include_rows`; else columns + full `row_count` + at most 50 rows, each cell
    cut at 200 **characters** with `…`; NULL cells stay `None`.
  - `render`: `## Database`, `## Schema`, `## SQL`, `## Selection`, `## Last error`, `## Result`;
    empty sections omitted; SQL/selection fenced as ```sql, error fenced plain; schema lines
    `CREATE TABLE [dbo].[t] ([id] int, …)` (VIEW/PROCEDURE/FUNCTION by kind, via `quote_ident`);
    result as a Markdown table with `NULL` and a `(n of m rows)` line when cut; `|` escaped, line
    breaks in cells folded to spaces.

## Tests

13 tests in `#[cfg(test)] mod tests`, each naming the bug it catches: bare name across schemas with
dbo first; bracketed/dotted names; qualified column reference; names in comments and strings; script
that does not tokenize; reserved words only quoted; dedup + 30-cap; rows dropped without the tick;
50-row / 200-char cut (accented, so a byte cut would panic); NULL stays NULL; empty sections omitted;
section order + stable render; Markdown table; `|`/newline escaping; no host/user/password in the
rendered text (built from a full `ConnConfig`, asserting `example.test`-style host, `sa`, `secret`
never appear).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All green: clippy `Finished dev profile` no warnings; `352 passed; 0 failed; 3 ignored` (lib),
`2 passed` (integration), `43 ignored` (live tests, need a server). `cargo fmt --check` clean.

Committed: `d2a7101 P-25: AI context: the app state the AI may see` (not pushed).

## Decisions not fixed by the design — flag if the review wants them different

- A bare T-SQL **reserved word** is never taken as an object name (a `RESERVED` list of the MSDN
  reserved words); quoted, it is. Without this, `ORDER BY` next to a table named `order` puts that
  table in every prompt.
- A script that does not tokenize (half-typed editor SQL) names **no** tables — fails closed, as the
  read-only gate does.
- `## Database` is left out entirely when neither database nor environment is known; a
  whitespace-only `selection`/`last_error` is stored as `None`.
- Identifier matching is `eq_ignore_ascii_case`: a name differing only in non-ASCII case (e.g. Turkish
  `İ`) is not matched.
- Nothing reads `selection` for table names, and the context never touches `ConnConfig` — only the
  `DbKey` the caller hands over.

KANBAN-DONE P-25
