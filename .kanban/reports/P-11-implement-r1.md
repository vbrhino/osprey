# P-11 — implement report (r1)

## Changed

- `src/model/export.rs` (only file touched, +481): `Format` (`ALL`, `extension`, `label`), `export`,
  one private writer per format (`write_csv`, `write_tsv`, `write_json`, `write_markdown`, `write_insert`),
  private escapers (`csv_field`, `tsv_field`, `markdown_cell`, `write_replacing`, `json_keys`),
  and `#[cfg(test)] mod tests` with 8 tests.
- Public signatures are exactly the ones in `.kanban/architecture.md`; column names in INSERT go through
  `crate::db::catalog::quote_ident`. JSON keys/values go through `serde_json::to_writer(&mut *out, …)`,
  no `serde_json::Value` tree. Every writer emits one row per iteration; no whole-output `String`.
- Commit `6f2273e P-11: streaming export writers (CSV, TSV, JSON, Markdown, INSERT)` on `kanban/P-11` (not pushed).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

Green: clippy `Finished` with no warnings; `test result: ok. 281 passed; 0 failed; 3 ignored` (lib),
plus the `tests/` and example targets ok. No `#[allow(..)]`, no `unwrap`/`expect` outside tests, no `Cargo.toml` change.

## Left open

- TSV turns each CR and each LF into a space, so a `\r\n` in a value yields two spaces (literal reading of
  the criterion). One space per line break would be a one-line change in `tsv_field` if the team prefers it.
- JSON output is compact (no trailing newline); pretty-printing was not in the acceptance criteria and is
  a caller choice for P-12 (file vs clipboard).
- `Format::ALL`/`extension`/`label` are unused until P-12/P-14 wire the export dialog.
- Streaming is enforced by construction (row-by-row `write_all`); the `DiskFull` test only proves a failing
  writer surfaces as `io::Error` instead of a truncated file.

KANBAN-DONE P-11
