# R-10 — implement report (r1)

Commit: `9a20f1e R-10: engine::Kind with caps and the read-only classifier` (branch of this worktree, not pushed).

## Changed files

- **`src/engine/mod.rs`** (new) — `Kind { Mssql, Redis }` with `ALL: [Kind; 2]`, `label`, `parse`
  (over `ALL`), `display`, `caps`, `default_port`, `check_read_only`; `Caps` with the seven feature
  fields; private `check_kv_script` (moved from `run_gate`: every non-empty line through
  `kv::command::parse_line` + `kv::readonly::check_read_only`, a parse error → `Refused`).
  Tests: caps table (Mssql all true / Redis all false), label round-trip over `ALL` + unknown label,
  default ports.
- **`src/lib.rs`** — `pub mod engine;`.
- **`src/store/profiles.rs`** — `Kind` definition removed, now `pub use crate::engine::Kind;`; every
  existing use compiles unchanged.
- **`src/ui/run_gate.rs`** — `decide(kind, script, read_only, override_on, confirm_writes)`;
  `decide_kv` and `decide_with` are gone, `reason` asks `kind.check_read_only`. The old
  `decide`/`decide_kv` tests now run as `decide(Kind::Mssql, …)` / `decide(Kind::Redis, …)`.
- **`src/ui/app/run.rs`** — `gate_for` passes `self.kind(profile_id)` (the link's profile kind);
  the actual-plan `decide` call likewise; no `is_kv` branch left in the gate path.
- **`src/ui/profiles.rs`** — local `default_port` and `kind_label` matches removed: the form uses
  `Kind::default_port` (through `switched_port`) and `Kind::display`, and the Kind selector iterates
  `Kind::ALL`. The `MSSQL`/`REDIS` name constants moved into the tests module so the drawn names the
  tests click stay an independent source.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```

All three green: `cargo fmt --check` clean, clippy clean with `-D warnings`, `cargo test -q` →
`898 passed; 0 failed; 5 ignored` for the lib, plus the integration/example targets
(`2 passed`, `6 passed`, `10 passed`, rest ignored).

## Left open

- `Kind::Elastic`, `ALL: [Kind; 3]` and its caps/ports come with R-18; `Caps` is not read anywhere
  yet — R-11 replaces the `is_kv` call sites with it.
- `src/ui/app/connection.rs` still seeds a new profile with `DEFAULT_PORT: 1433` (not a `Kind::`
  match, out of this card's scope).
- `Backend::kind()` (architecture) does not exist yet — R-12; the gate reads the kind off the link's
  profile instead.

KANBAN-DONE R-10
