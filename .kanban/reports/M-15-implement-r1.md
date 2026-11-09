# M-15 — implement report (r1)

## Changed

| File | What |
|---|---|
| `tests/live.rs` (+34 / −22) | only file touched |

- `//!` doc now names all three variables and the full command:
  `MSSQL_TEST_HOST=<host> MSSQL_TEST_PORT=<port> MSSQL_TEST_PASSWORD=<pw>` in front of
  `cargo test --test live -- --ignored`.
- `live_server()` reads the three variables; the port is parsed to `u16`. Any one missing, or a port
  that does not parse, panics with one message naming all three:
  `MSSQL_TEST_HOST, MSSQL_TEST_PORT and MSSQL_TEST_PASSWORD together name the server these tests run against`.
  Nothing is read from a default and no connection is attempted before all three are present.
- `connected_worker()` builds the `ConnConfig` once and reuses its `display_name()` (`sa@host:port`)
  in the connect assertion's message — that message was the file's second literal `localhost:1433`.
  The asserted pattern (`Event::Connected { server } if !server.is_empty()`) is unchanged.
- The six `#[ignore = …]` reasons now name all three variables instead of only the password.

No literal host or port left in the file: `grep -n 'localhost\|1433' tests/live.rs` → no match.
No test assertion changed; nothing under `src/` touched.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All green: clippy `Finished dev profile … in 1.22s` (no warnings, `-D warnings`),
`cargo fmt --check` clean, `cargo test -q` → `88 passed; 0 failed; 2 ignored` (lib),
`6 ignored` (test binary `live`, still `#[ignore]`d), `2 passed` (example `bench_ingest`).

Per the brief the live tests were not run; the acceptance run
`MSSQL_TEST_HOST=… MSSQL_TEST_PORT=… MSSQL_TEST_PASSWORD=… cargo test --test live -- --ignored`
is left to the overseer.

## Open / for the overseer

- Guard not unit-tested: a test for the missing-env panic would mutate process-global env vars and
  race the other tests in the same binary; the card asks for none. The panic path is compile-checked
  by `clippy --all-targets`.
- Empty-but-set variables (e.g. `MSSQL_TEST_PASSWORD=`) count as present and reach the connect
  attempt; only an absent variable or an unparseable port fails the guard. Say the word if empty
  should count as missing.
- Commit on `kanban/M-15`: `93b6aa9`. Not pushed.

KANBAN-DONE M-15
