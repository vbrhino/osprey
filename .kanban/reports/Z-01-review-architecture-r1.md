# Z-01 review — architecture, round 1

Checked: `git diff build...HEAD` against `.kanban/architecture.md` (§ Windows authentication), the card scope, and threading rules. `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all pass (1636 passed).

## Conformance
- Signatures match architecture.md: `Auth::Windows` (label `windows`) in `store/profiles.rs`; `ConnConfig.auth: Auth` in `conn/config.rs`.
- `to_tiberius` picks `AuthMethod::windows` / `sql_server` as specified.
- Only Cargo files touched: `Cargo.toml` features (named by the card), `Cargo.lock`, and `vendor/tiberius/Cargo.toml` (sspi 0.23, documented in architecture.md). No `lib.rs`/`mod.rs` changes.
- No new threads, channels or blocking calls. The DB thread still owns the client. No reconnect or retry path added; `Command::Connect` is sent only from `ui/link.rs` on a user action.
- No new traits, generics or abstractions.

## Findings
- `src/conn/config.rs:5` — `conn` now imports `store::profiles::Auth`. This is not a defect: `conn/probe.rs:6` already imports `store::profiles::Kind`, so the layering has precedent. Noted only; no action.
- `src/ui/connect.rs:13` — `validate` is unchanged, so a Windows user with no `DOMAIN\` passes validation and is sent as a bare name. Not required by the card's acceptance criteria. If a login without a domain turns out to matter, that is a follow-up card.

No actionable defects in this facet.

VERDICT: accept
KANBAN-DONE Z-01
