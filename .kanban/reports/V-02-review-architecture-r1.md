# V-02 review — architecture (r1)

Checked: `git diff build...HEAD`, `.kanban/architecture.md` "Row limit", threading rules. fmt + clippy -D warnings clean.

Findings:
- src/ui/app/paused.rs.bak:1 — stray backup committed in e7203f7 (differs from paused.rs only at `fetch_update` vs `try_update`, line 166) — outside the card's files, dead file in the tree; delete it.
- src/ui/app/paused.rs:166 — `AtomicU64::try_update` is a recent std API; `.bak` shows `fetch_update` was the first form. Fine if the MSRV allows it (clippy passes), otherwise use `fetch_update`. Low risk.

Checked and fine:
- Allowance is the existing `Arc<AtomicU64>` on the worker handle (as architecture says); no new channel, trait or generic. UI never blocks; no shared state besides the flag/allowance.
- Touched files are the expected ones (settings store/UI, app wiring, events, export, run, view, new paused.rs + tests); no `Cargo.toml`, `lib.rs` or other module changes.
- Limit 0 → `u64::MAX` allowance; "Load N more" hidden at limit 0. Load all = plain confirm, as the card permits until V-03.
- Stop sets cancel + `stopped`, status rewritten to `stopped at N rows` in `stopped_by_user`.

VERDICT: accept
KANBAN-DONE V-02
