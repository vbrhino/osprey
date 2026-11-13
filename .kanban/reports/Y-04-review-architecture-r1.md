# Y-04 review — architecture (r1)

Checked: `git diff build...HEAD`; `cargo fmt --check`, `clippy -D warnings`, `cargo test -q` all clean.
`.kanban/architecture.md` has no Y-04 section, so no binding signatures to compare; judged against the card brief.

Findings:
- src/conn/probe.rs:1-23 — new `conn` module imports `db`, `es`, `kv`, which themselves import `conn::config`: the base config module gains an upward dependency (cycle at module level). Card allows "one dispatching on Kind"; it would sit more naturally in `ui/` (next to `ui/connect.rs`) or as a fn in `engine/`. Not a defect, `conn/mod.rs` edit and a new public `test_connection` are outside architecture.md — owner may want it recorded there.
- src/ui/profiles.rs:46 — `POSITIVE` duplicates the literal `0x4c,0xaf,0x50` already in src/ui/schema_compare.rs:358; two copies of one colour. Minor.
- src/ui/app/connection.rs:~566,~598 — no blank line between `show_profile_form`/`start_test`/`stored_password` and the next `///` item (rustfmt does not enforce). Cosmetic.
- src/ui/profiles.rs:136-150 — `run_test` spawns a raw `std::thread` per click, outside the engine/worker pattern. Acceptable for a one-shot short-lived connection (mpsc, UI never blocks, drop of receiver discards result); no change needed.
- src/ui/profiles.rs (`test_wanted` / `take_test_request` / `run_test` / `fail_test`) — four-step handshake between form and App is needed only because the keychain lives in `App`; it is the smallest seam that keeps the form free of the store. No over-engineering found beyond this.
- src/es/worker.rs `root`/`version_text` split and src/db|kv `test_connect` reuse existing `connect`/TLS/auth paths; no duplicated handling. Redis's extra `PING` is justified (INFO denial is tolerated by `connect`).
- Threading: UI never blocks, no client shared across threads, channels are `std::sync::mpsc`. Scope: no changes to saved-profile connect, credential store, Cargo.toml or lib.rs.

No actionable defects in this facet.

VERDICT: accept

KANBAN-DONE Y-04
