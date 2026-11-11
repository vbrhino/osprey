# Q-23 — App: Redis connections — implement r1

## What changed

| File | Change |
|---|---|
| `src/ui/run_gate.rs` | `pub fn decide_kv(script, read_only, override_on, confirm_writes) -> Gate` + `check_kv_script` (each non-empty line through `kv::command::parse_line` + `kv::readonly::check_read_only`; an unparsable line is a write). 4 tests. |
| `src/ui/link.rs` | `Backend::Kv(KvHandle)`, `Link.keys: KeyTree`, `Link::is_kv`, `events()`/`cancel_flag()` cover both backends. |
| `src/ui/app.rs` | `spawn_kv: Box<dyn FnMut() -> KvHandle>` (injected, also in `with_worker`); `key_kinds` (per profile, filed from `KeysScanned`); `connect_error` (per profile, shown in the tree); `apply_event` routes `KeysScanned`/`ScanFailed` to `link.keys` and resets the key tree on `Connected`; `on_exit` sends `KvCommand::Shutdown`; `show_search` returns for a Redis tab (no Ctrl+P). |
| `src/ui/app/connection.rs` | `open_link` picks the thread by `profile.kind`; `open_connection` builds `KvConfig::from_conn` before spawning — a bad index sets `profile_error` + `connect_error` and starts no thread; `send_kv` / `thread_stopped`; `disconnect_link` sends `KvCommand::Disconnect`; `request_databases` skips Redis; `tab_is_kv`; tree actions `Kv{command}` and `OpenKey`. |
| `src/ui/app/run.rs` | `gate_for` picks `decide_kv` for a Redis link, `decide` for SQL; `send_run` sends `KvCommand::Execute{script, allow_write}`; `explain` refuses with `NO_PLAN_FOR_REDIS`. History recording is unchanged and lands under the Redis `DbKey` the worker reports. |
| `src/ui/app/panels.rs` | `open_key_tab` (`tabs.open_key` + editor text `view_command(key, kind)` + run); `show_editor` passes no catalog and drops `Explain` for a Redis tab. |
| `src/ui/app/ai.rs` | `show_ai_panel` draws `NO_AI_FOR_REDIS` for a Redis tab — no request buttons. |
| `src/ui/app/view.rs` | passes `connect_error` to `show_tree`. |
| `src/ui/conn_tree.rs` | key tree under an open Redis profile (`KeyTreeAction::Send` → `TreeAction::Kv`, `Open` → `OpenKey`); `show_tree` gains `failed: &HashMap<i64, String>` and draws why a profile did not open under its row. |
| `src/ui/app/tests/{mod,redis}.rs` | fake Redis spawner (`KvWorkers`, `queued_kv_spawner`, `dead_spawner`), `open_redis` helper, 6 tests. |

New public items beyond architecture.md: `Link::is_kv`, `TreeAction::Kv { profile_id, command }` (the key tree's `Scan` has to reach the thread), `run_gate::decide_kv` (from the brief), and the extra `failed` parameter of `show_tree`.

## Verification

```
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test -q
```
Green: clippy no warnings; `845 passed; 0 failed; 5 ignored` (lib), plus the integration suites (43 + 16 ignored, 2 passed).

## Commits on this branch

- `Q-23: Redis links, gate, key tree and disabled AI/Explain/palette wired into the app`
- `Q-23: tests for Redis connect, gate, key tree and the tools that stay off`

## Left open

- **Completion is only half off.** `ui/editor.rs` is outside the card's boundaries, so the app can only pass an empty catalog for a Redis tab: no table/column candidates, but `complete()` still offers SQL keywords, and the editor's own `Explain` button cannot be greyed out from here — clicking it on a Redis tab says "a Redis connection has no execution plan" in the status line and sends nothing. Fully disabling both needs a switch in `editor::Editor::show` (or `complete`).
- The key kind for `view_command` comes from an app-side map filled by `KeysScanned`; a key opened before its scan answer (not reachable through the tree) falls back to `TYPE key`.
- Live check on 127.0.0.1:16379 (browse, open a hash, `GET` allowed / `SET` refused) is the overseer's criterion, not run here.

KANBAN-DONE Q-23
