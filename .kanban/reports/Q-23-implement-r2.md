# Q-23 — App: Redis connections — implement r2

Round 2: the architecture and test-coverage findings from r1. Code was already on the branch.

## Findings fixed

| Finding | Fix | File |
|---|---|---|
| arch: `decide_kv` copied the whole branch structure of `decide`, plus `kv_reason` copying `gate_reason` — two gates that will drift | one private `decide_with(script, classify: fn(&str) -> Result<(), Refused>, read_only, override_on, confirm_writes)`; `decide` passes `sql::readonly::check_read_only`, `decide_kv` passes `check_kv_script`; one `reason()` | `src/ui/run_gate.rs` |
| arch + test-coverage: Ctrl+P still opened the palette on a Redis tab; the test was vacuous (a fresh egui `Window` draws nothing on its first frame) | `show_search` returns for `tab_is_kv()` **before** `palette.open()`; the test now draws two frames and asserts the hint **is** drawn over a SQL tab (`ctrl_p_still_opens_the_search_on_a_sql_tab`) so the Redis half can fail | `src/ui/app.rs`, `src/ui/app/tests/redis.rs` |
| arch: `key_kinds` not cleared in `close_link` | removed there, like `databases` | `src/ui/app/connection.rs` |
| arch: Explain refused twice (editor action intercepted in `panels.rs`, again in `run.rs`) | dropped the `panels.rs` interception; the refusal lives in `explain()` only, so every caller (editor button, menu, palette) goes through it | `src/ui/app/panels.rs`, `src/ui/app/run.rs` |
| arch: `send_to`/`send_kv` dropped a misrouted command without a trace | `misrouted(command, backend)` — `debug_assert!` on the mismatch, false in release. This found a live case: `ContextChanged` sent `Command::LoadCatalog` to a Redis link, now guarded in `request_catalog` | `src/ui/app/connection.rs`, `src/ui/app/panels.rs` |
| code: `.cloned().unwrap_or_default()` for the key kind | borrow: `.map_or("", String::as_str)` | `src/ui/app/panels.rs` |
| code: duplicated `KeysScanned`/`ScanFailed` arms | one arm, `note_key_kinds` for the scan answer | `src/ui/app.rs` |
| code: `thread_stopped` said "the database thread stopped" for a Redis link | "the connection thread stopped" (two assertions in `tests/tabs.rs` updated) | `src/ui/app/connection.rs` |
| code: doc said "this round the AI works on SQL only" (a log, not current truth) | "the AI works on SQL." | `src/ui/app/ai.rs` |

## New tests (`src/ui/app/tests/redis.rs`, harness `tests/mod.rs`)

- `ctrl_p_still_opens_the_search_on_a_sql_tab` — the positive control that makes the Redis Ctrl+P assertion able to fail (finding 1).
- `disconnecting_a_redis_connection_sends_its_own_disconnect` — `KvCommand::Disconnect` on the fake thread, link gone (finding 3).
- `cancelling_a_redis_query_raises_the_redis_threads_flag` — the fake spawner now hands the test the `Arc<AtomicBool>` of the thread it created, so the flag read is the handle's own, not the accessor's (finding 4).
- `a_key_of_unknown_kind_is_opened_with_type` — the `TYPE` fallback the r1 comment claimed (finding 5).
- `a_fixed_profile_stops_complaining_in_the_tree` — bad index → fixed profile → connect → the error line under the row is gone (finding 6).

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green: clippy no warnings; `850 passed; 0 failed; 5 ignored` (lib), integration suites unchanged.

## Commits this round

- `Q-23: one gate with a swappable classifier, Ctrl+P off for Redis, no misrouted commands`
- `Q-23: tests for Redis disconnect, cancel, unknown kind, stale tree error and Ctrl+P both ways`

## Left open

- **Completion is still only half off** (AC 4). `ui/editor.rs` is outside the card's boundaries, so a Redis tab can only be given an empty catalog: no table/column candidates, but `complete()` keeps offering SQL keywords and the popup still opens on Ctrl+Space or a word character. Truly switching it off needs a flag in `editor::Editor::show` (or a `complete` that returns nothing for an empty catalog) — a card for `ui/editor.rs`, not this one. No test added for it, since the half that exists (empty catalog) has no observable difference until the popup is driven.
- The Explain button of the editor is drawn by `editor.rs` and cannot be greyed out from here; on a Redis tab clicking it says "a Redis connection has no execution plan" in the status line and sends nothing.
- `TreeAction::Kv { profile_id, command }` and the `failed: &HashMap<i64, String>` parameter of `show_tree` are public surface beyond architecture.md's fixed list; the overseer should fold them into architecture.md so later cards code against the current contract.
- Live check on 127.0.0.1:16379 (browse, open a hash, `GET` allowed / `SET` refused) is the overseer's criterion, not run here.

KANBAN-DONE Q-23
