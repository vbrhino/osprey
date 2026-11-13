# Y-01 implement r2

## Changed
- No code change in r2. The r1 implementation (commits 928d18b, 4fe70d0) already covers the brief; the r1 verify log ended in `No space left on device`, so r2 re-ran verification.
- r1 files: `src/store/profiles.rs`, `src/store/db.rs` (migration 7 + test), `src/ui/profiles.rs` (auth choice + kittests), `src/ui/app/connection.rs` (`open_connection`/save skip keychain on `Auth::None`), `src/ui/app/tests/es.rs`, `tests/live_es.rs`, `Profile` literals in tests/uat and `examples/perf_frames.rs`.

## Verification
`CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q` -> exit 0; lib 1471 passed, 0 failed. Log: `.kanban-out/Y-01-verify.log`.

## Open
- Live ES test `a_profile_without_credentials_lists_indices_or_is_refused_as_unauthenticated` not run: nothing listens on 127.0.0.1:19200 (curl: no connection). Compiles, `#[ignore]`.
- Disk has 6.7 GiB free; builds use the lean env vars above.

KANBAN-DONE Y-01
