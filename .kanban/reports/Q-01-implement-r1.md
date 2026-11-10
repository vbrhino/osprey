# Q-01 — implement report (r1)

Commit `2fe8b5f Q-01: pin the redis crate` on branch of worktree `.worktrees/mssql-ui/Q-01`.

## Changed files

| file | change |
| --- | --- |
| `Cargo.toml` | one line appended to `[dependencies]`: `redis = { version = "=1.8.1", default-features = false, features = ["tls-rustls", "tls-rustls-insecure", "tls-rustls-webpki-roots"] }` |
| `Cargo.lock` | +323 lines: `redis v1.8.1` and its transitive deps (`arcstr`, `combine`, `itoa`, `percent-encoding`, `ryu`, `socket2`, `url`, `idna`/`icu_*`, `rustls-native-certs`, `aws-lc-rs`/`aws-lc-sys`) |

No code touched — card scope is one line, out of scope: any code.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

- `cargo fmt` — no changes, clean.
- `cargo clippy --all-targets -- -D warnings` — green, `Finished dev profile in 49.40s`, no warnings.
- `cargo test -q` — green: `611 passed; 0 failed; 4 ignored` (unit), `0 passed; 43 ignored` (integration,
  all ignored), `2 passed` (example `bench_ingest`).
- `cargo build` — green (`Finished dev profile`).

## rustls dedup check

`cargo tree -d -e normal | grep -i rustls`

```
│   └── rustls-native-certs v0.8.5
```

That single hit is a child line under the pre-existing duplicate `security-framework v3.7.0`
(keyring + rustls-native-certs + tiberius), not a duplicated `rustls`. `rustls` itself does not appear in
the duplicate list at all.

Lock file has exactly one `rustls`:

```
name = "rustls"
version = "0.23.46"
```

`cargo tree -e normal -i aws-lc-rs` confirms one shared crypto backend for both clients — redis and
tiberius (via `tokio-rustls v0.26.6`) both resolve to `rustls v0.23.46` + `aws-lc-rs v1.19.0`; no `ring`
in the normal graph.

## Notes / open

- Brief's **Standards** block carries the generic line "No new dependency; do not edit `Cargo.toml`",
  which contradicts its **Goal/Constraints/Scope** ("append this one line to `[dependencies]`", card scope
  "`Cargo.toml`: one line"). Followed the card-specific instruction; the Standards line is boilerplate for
  code cards.
- `aws-lc-sys` (C build) now enters the graph as rustls' default crypto backend. It was already required by
  tiberius' rustls before this card, so no new build dependency class; flagging it for the Redis cards
  (compile time on fresh checkouts).
- Nothing else left open; redis is unused by code yet, so the next Redis cards (`src/kv/`) build on it.

KANBAN-DONE Q-01
