# F-24 review — architecture

Scope: `git diff build...HEAD` (7 files). No new modules beyond `ui/app/kill.rs`; threading untouched (kill rides `send_run`, DB thread owns the client, UI does not block).

## Findings

1. src/ui/app/follow.rs:90-101 — **Kill entry is unreachable in the real UI.** `follow_link` destructures `(profile_id, tab.table(), set_of(..))` and returns early when the tab is not a table tab (`TabSource::Table`). The Activity result is a free-query tab, so `tab.table()` is `None` and the new `kill_session` branch (line 98-100) never runs. The grid shows `Kill session…` (view.rs:858) and a click does nothing. Tests call `app.kill_session(..)` directly (tests/kill.rs), so they cannot catch it. Feature is dead on arrival; needs a dispatch that does not depend on a table tab and a test that goes through `GridAction::Follow`.
2. src/ui/app/follow.rs:97-100 + view.rs:858 — **Kill dispatched by positional coupling.** Meaning of `link` is "index == `targets.len()`", relying on `follows.grid.extend(kill_link)` happening after `follows_of` in a different file. Any change to how entries are appended breaks it silently, and it overloads a function documented as "following a foreign key". Give the kill entry its own identity (e.g. a separate `GridAction`/label match in view.rs:918 before `follow_link`) instead of an implicit index.
3. src/ui/app/kill.rs:27-35, view.rs:858 — **Entry offered on the app's own session row.** AC "never offered for the app's own session" is only met as "refused after click" (implement r1 admits this). `kill_link` is per-set, not per-row; `GridLink` has no row filter. Either the grid action is filtered per row within the card's boundary, or this is an AC gap to escalate to the overseer; as built the AC is not satisfied.
4. src/ui/app/run.rs (4 hunks) — `override_on`, `blocked`, `refused_while_running`, `ask` widened to `pub(super)`. Minimal and acceptable, but it duplicates the gate preamble (`blocked`/`refused_while_running`/read-only check) of the run path in `kill_session`; check `architecture.md` names a shared entry before accepting a second copy of the gate logic. Low severity.
5. src/ui/app/kill.rs:99 — `current_database().unwrap_or_default()` passes an empty database name into the question when none is selected; harmless but untested. Low.

## Not findings
- Extra tab per kill (`send_kill`) is a deliberate choice to show server errors verbatim; consistent with the AC.
- No traits/generics added; no `Cargo.toml`/`lib.rs` changes.

VERDICT: rework

KANBAN-DONE F-24
