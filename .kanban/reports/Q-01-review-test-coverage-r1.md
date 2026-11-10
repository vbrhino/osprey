# Q-01 review — test-coverage (r1)

Diff: `Cargo.toml` +1 dependency line, `Cargo.lock` regenerated. No code, no tests; card says "any code" is out of scope.

Checks run: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all green (0 tests in the lib/bin run, ok).

Acceptance criteria:
- Line added, build/clippy/fmt/test green: verified by the toolchain run. A unit test cannot meaningfully cover a dependency pin.
- No second rustls major: `cargo tree -d -e normal | grep rustls` → only `rustls-native-certs v0.8.5` (a duplicate of a different crate, not rustls). `cargo tree -e normal -i rustls` → single `rustls v0.23.46`, used by `redis v1.8.1` and `tokio-rustls v0.26.6` (tiberius).

Findings: none. No behaviour is added, so no test is missing and no test is superfluous.

VERDICT: accept

KANBAN-DONE Q-01
