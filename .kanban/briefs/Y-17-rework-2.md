# Y-17 — TLS checkbox labelled and defaulted per kind

You implement card Y-17 of the board in `.kanban/`. Read `.kanban/architecture.md` (the design; its
signatures are binding) and the card `.kanban/*/Y-17-*.md` (acceptance criteria). Nothing else on the
board concerns you.

## Goal
Owner (WSL): could not find how to turn TLS off for a Redis profile; the checkbox is labelled
`Encrypt connection` (`src/ui/profiles.rs`, cfg.encrypt, default true for every kind), and a plain Redis on
6379 failed with it on.

## Constraints
- Label per kind: SQL Server `Encrypt connection (TLS)`; Redis and Elasticsearch `TLS`. Hover text says what
  it does.
- Default for a new profile: SQL Server on (as today), Redis off, Elasticsearch follows the URL scheme in
  the host (`https://` on, `http://` or none off) and the checkbox stays editable.
- When the kind changes in a new profile, the default follows unless the user touched the box.
- `Trust server certificate` is shown only when TLS is on.
- Existing saved profiles keep their stored value.

## Boundaries
`src/ui/profiles.rs`, tests. No change to how TLS is negotiated.

## Working rules
- Commit after every step that compiles (`git add -A && git commit -m "<id>: <step>"`).
- Edit files with your edit/write tool, never with a long heredoc in bash.
- Build in this worktree's own `target/`; never set `CARGO_TARGET_DIR` to a shared dir.
- `src/ui/app.rs` holds the struct, constructors and `impl eframe::App`; methods go to `src/ui/app/*.rs` by
  concern, tests to `src/ui/app/tests/*.rs`.
- Tests never touch the real data dir, the real OS keychain or a real vault file: use temp dirs and the
  existing seams (`trait Vault` in `src/store/secrets.rs`, `Keychain` fn pointers in `src/ui/app.rs`).
- Test servers: SQL Server 127.0.0.1:14330, Redis 127.0.0.1:16379, Elasticsearch 127.0.0.1:19200, password
  `Local_Test_9!`. Never port 1433. Live: prefix `MSSQL_TEST_HOST=127.0.0.1 MSSQL_TEST_PORT=14330
  MSSQL_TEST_PASSWORD='Local_Test_9!' REDIS_TEST_HOST=127.0.0.1 REDIS_TEST_PORT=16379
  REDIS_TEST_PASSWORD='Local_Test_9!' ES_TEST_HOST=127.0.0.1 ES_TEST_PORT=19200 ES_TEST_PASSWORD='Local_Test_9!'`
  to `cargo test --test <live|live_redis|live_es|uat> -- --ignored --test-threads=1`.

## Acceptance criteria
- [ ] kittest: a new Redis profile shows `TLS` unchecked and no trust-cert box
- [ ] kittest: a new ES profile with host `https://x.example.test` has TLS checked, with `http://` unchecked
- [ ] kittest: a new SQL profile shows `Encrypt connection (TLS)` checked
- [ ] kittest: editing a saved Redis profile with encrypt=true keeps it checked

## Standards
- Rust 2024. `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean. No `#[allow(..)]`.
- No `unwrap()`/`expect()` outside tests. No new dependency; do not edit `Cargo.toml`.
- Every public item gets a one-line `///` doc. No comments that restate the code.
- Tests in `#[cfg(test)] mod tests` at the bottom of the file. Every test catches a plausible bug: name it
  in a one-line comment above the test. No test for coverage only, no two tests for the same bug, no tests
  of private helpers.
- Implement the exact public signatures from `.kanban/architecture.md`; do not add public items beyond them.
- Never put a real hostname, user or password in code or tests: use `example.test`, `sa`, `secret`.

## Verification
Run before reporting done (cargo is `~/.cargo/bin/cargo` if not on PATH):
```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
All three must be green. Commit your work on this branch (`git add -A && git commit -m "<id>: <title>"`).
Never connect to a server on port 1433: on this machine it is a tunnel to a client's server.


## Rework round 2: fix these review findings (your code is on this branch)

### architecture
# Y-17 review — architecture, r1

Scope ok: only `src/ui/profiles.rs` + one label in `test_connection.rs`; no public signature, module, Cargo or threading change. fmt, clippy -D warnings, tests (1590) pass.

Findings:
- src/ui/profiles.rs:127-129 — `ProfileForm::new` overwrites `cfg.encrypt` for every `id.is_none()` profile, but `TreeAction::Duplicate` (src/ui/app/connection.rs:545-547) also hands in a copy with `id = None`. Duplicating a saved Redis/ES profile with TLS on silently drops TLS; duplicating a SQL profile with encrypt off silently turns it on. The default belongs to the New path only (`new_profile` in connection.rs:683), or the form must tell New from Duplicate. Real defect: a duplicate stops matching its source. No test covers it.
- src/ui/profiles.rs:313-319 — the trust box is only hidden when TLS is off; `trust_cert` keeps its value and is saved. `new_profile` starts with `trust_cert: true`, so a new Redis/ES profile saves `trust_cert=true, encrypt=false`, and ticking TLS then shows "Trust server certificate" already ticked (insecure TLS by default). Card says "trust-cert only with TLS": clear `trust_cert` when TLS is unticked (or default it false for Redis/ES). Minor.




### test-coverage
# Y-17 review — test-coverage (r1)

Tests pass (`cargo test -q`). Findings:

- src/ui/profiles.rs (`a_new_elasticsearch_profile_follows_the_scheme_until_touched`) — AC2 "TLS checked, `http://` unchecked" is asserted only on `form.profile.cfg.encrypt` after `open`, never on the drawn checkbox. A bug where the checkbox is drawn from something else (or the label `TLS` is missing for Elastic) passes. Draw a frame and assert the `TLS` label for Elastic too. Why: the AC is about what the user sees.
- src/ui/profiles.rs:258 (`follow_default_encrypt` on `host.changed()`) — no test types an `https://` host into a new ES profile (or a new Redis profile, or switches ES → http) and sees TLS follow. Only the `open()`-time default is tested. Removing the call at the host edit leaves every test green. Why: the main ES path is a pasted or typed address, not a pre-filled one.
- src/ui/profiles.rs — no test that the trust box shows when TLS is on and hides again when TLS is ticked off (SQL/ES). Only "Redis new: no trust box" and the saved-Redis label list cover it. If the gate is inverted or removed for ES/SQL, nothing fails. Why: "trust-cert only with TLS" is a scope bullet; one direction is tested, on one kind.
- src/ui/profiles.rs (`a_saved_redis_profile_keeps_its_tls`) — asserts only `cfg.encrypt` after `open`; it would pass even if the checkbox rendered unchecked. Also does not cover the saved profile after a kind switch or host edit (`id.is_some()` guard in `follow_default_encrypt`). Assert the drawn state, and edit the host on a saved ES http profile to check encrypt stays.
- Format: the ACs ask for kittest tests; the new tests are shape/unit tests via `frame()`, not kittest. Acceptable only if checkbox state is observable there, which it is not (shapes give text, not checked state). AC1 (`TLS` unchecked on a new Redis profile) is verified through the field, not the widget. Prefer one kittest per AC (`get_by_label("TLS")` toggled state) in src/ui/app/tests/.
- src/ui/app/tests/test_connection.rs:244 — now clicks `TLS`, but the profile under test must be one where the label is `TLS` or `Encrypt connection (TLS)` by kind; the exact `get_by_label("TLS")` only works for Redis/ES. Fine if the profile is Redis/ES; confirm it is, otherwise the test is vacuous or fails on SQL (it passes now, so OK).
- No test that the hover texts or that unticking TLS leaves a stale `trust_cert=true` in the saved config. Minor.




