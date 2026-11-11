# Q-19 — implement r1

## Changed files

- `src/kv/readonly.rs` (new) — the Redis read-only gate.
  - `const ALLOWED: &[&str]` — 75 plain read commands, upper-cased, sorted.
  - `const ALLOWED_SUB: &[(&str, &str)]` — 18 `(command, subcommand)` read pairs, upper-cased, sorted
    (`OBJECT ENCODING|FREQ|IDLETIME|REFCOUNT`, `MEMORY USAGE`, `XINFO STREAM|GROUPS|CONSUMERS`,
    `CLIENT INFO|LIST|GETNAME|ID`, `CONFIG GET`, `COMMAND COUNT|INFO|DOCS`, `SLOWLOG GET|LEN`).
  - `pub fn check_read_only(args: &[String]) -> Result<(), crate::sql::readonly::Refused>` — exactly the
    architecture signature; `binary_search` on the upper-cased name, then on the `(name, sub)` pair.
    Empty argument list → `Refused("empty command")`; anything else →
    `Refused("<CMD> can change data or block the server")`, so the message reads
    `read-only connection: SET can change data or block the server`.
  - 9 tests in `#[cfg(test)] mod tests`, table-driven: every allowed command and every allowed pair is
    named literally in the test table (not read back from the consts), every listed refusal is checked
    against the exact message, subcommand refusals (`CLIENT KILL`, `CONFIG SET`, `OBJECT HELP`,
    `SLOWLOG RESET`, `XINFO HELP`), bare parents (`CONFIG`, `CLIENT`, `OBJECT`, `MEMORY`, `XINFO`,
    `COMMAND`, `SLOWLOG`), case-insensitivity, arguments after the name not changing the verdict
    (`SCAN 0 MATCH user:* COUNT 1000`), empty command, and both consts being strictly sorted.
- `src/kv/mod.rs` — `pub mod readonly;`.

No other file touched; `Cargo.toml` unchanged, no new dependency, no `#[allow(..)]`, no
`unwrap()`/`expect()` outside tests.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: clippy `Finished dev profile … no warnings`, `cargo test -q` →
`727 passed; 0 failed; 5 ignored` (lib), plus the 43 ignored integration tests and 2 example tests as
before. `cargo test -q --lib kv::readonly` → `9 passed`.

Mutation check (AC "a mutation that drops any one entry fails a test"): removed `"LPOS"` from `ALLOWED`
and `("SLOWLOG", "LEN")` from `ALLOWED_SUB` → `every_allowed_command_passes` failed with
`LPOS must be allowed` and `every_allowed_subcommand_pair_passes` failed with `SLOWLOG LEN must be
allowed`. File restored afterwards; the committed version is the unmutated one.

## Commit

`a9f171e Q-19: Redis read-only allow list` on `kanban/Q-19` (not pushed).

## Left open

- Applying the gate on the worker (`kv::worker`, Q-21) is out of scope per the card.
- The refusal reason names the command, not the subcommand (`CLIENT KILL` → `CLIENT …`), as the brief's
  message template `<CMD> can change data or block the server` implies.
- `SELECT` (switches database, changes no data) and `DUMP`/`SORT_RO` are allowed per the card's list.

KANBAN-DONE Q-19
