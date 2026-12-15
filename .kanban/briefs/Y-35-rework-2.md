# Y-35 — Pulsar topic page: messages tab

You implement card Y-35 of the board in `.kanban/`. Read `.kanban/architecture.md` (section "Object tree
views" is binding: its signatures, names and order) and the card `.kanban/*/Y-35-*.md`. Nothing else on the
board concerns you.

## Goal
The Messages tab of P:A; analysis §3/§6 (`~/Agent/ce/mssql-ui/pulsar-analysis.md`): `examinemessage` / `ledger/{l}/entry/{e}` / `messageid/{ts}`.

- Local test broker: `apachepulsar/pulsar:4.0.4` standalone, container `mssql-ui-pulsar`, admin
  `http://127.0.0.1:18080` (no auth). Live tests in `tests/live_pulsar.rs`, `#[ignore]`, env
  `PULSAR_TEST_URL=http://127.0.0.1:18080`; they refuse any URL whose host is not loopback. Never contact an
  `*.example.test` host.

## Boundaries
`src/pulsar/*`, `src/ui/topic_view.rs`, `src/ui/app/*`, `tests/live_pulsar.rs`, tests.

## Standards
- Every test catches a plausible bug; name it in one comment line above the test. No test for coverage only,
  no two tests for the same bug, never test a private helper directly.
- One-line `///` doc on every new item, saying what it is, not what it was.
- `cargo fmt`, clippy `-D warnings`; no `unwrap()` outside tests.
- Row heights stay fixed (`tree_row_height` / `branch_row_height`): `show_rows` virtualises on them.

## Verification
`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test -q`, plus the live SQL suite when
the card touches a query (`--test live -- --ignored --test-threads=1`, prefix in the working rules). The
release-only sort perf test may fail in debug; say so, do not touch it.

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


## Rework round 2: fix these review findings (your code is on this branch)

### code-guidelines
# Y-35 review r1 — code-guidelines

Checked: `cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` clean, no `#[allow]`, no non-test `unwrap()`, every new item has a `///`. I did not run `cargo test`.

## Findings

1. `src/pulsar/messages.rs:263-269` and `src/ui/topic_view.rs:325-331` — `matches` allocates twice per message: `String::from_utf8_lossy(..).to_lowercase()` of the whole payload, plus `grep.to_lowercase()`. `show_messages` runs it over every message on every frame while the grep is non-empty (hover and scroll repaint too). Worst case is 1 000 messages × up to 1 MiB lowercased per frame. This is the hot-path allocation the facet names. Fix: a case-insensitive search that does not allocate, or filter once when the grep or the list changes and keep the `kept` indices.
2. `src/pulsar/worker.rs:825`, `848`, `883` — `walk_back`, `walk_front` and `walk_from` loop on the raw `count`. `Ask::count()` (clamp 1..=`MAX_MESSAGES`) is used only by `messages::file`. A `PulsarCommand::Messages` with `Latest(0)` walks nothing, while the list window is clamped to 1. A count over the cap walks every request and then drops the extras. Use `ask.count()` in `walk` and pass it down. The ceiling then has one owner, not the DragValue plus `file`.
3. `src/pulsar/messages.rs:90-91` — two match arms with identical bodies. Merge into `Ask::Latest(count) | Ask::Earliest(count) | Ask::From { count, .. } => count.clamp(1, MAX_MESSAGES)`.
4. `src/pulsar/messages.rs:236` — `body.iter().take(MAX_PAYLOAD_BYTES).copied().collect()` goes byte by byte. Use `body[..body.len().min(MAX_PAYLOAD_BYTES)].to_vec()`.
5. `src/pulsar/worker.rs:858` — `last = Some(message.id.clone())` clones the id on every step. Compare against `last` before `ship` moves the message, or keep the last position as a `Position` via `header_position`.
6. `src/pulsar/worker.rs:764-768` — `failure` allocates the `reason` with `str::to_owned` only to format it. Borrow it: parse into `Value`, then `if let Some(reason) = body["reason"].as_str()`.
7. `src/pulsar/worker.rs:903-905` — `body(..).ok()` drops the broker's error on the ledger hop, so a refused or failed hop ends the walk silently as a short list. Surface the error when it is not an end-of-topic answer.
8. `src/ui/topic_view.rs:429-437` — `show_row` clones `key` and `id` into `String`s each frame for each visible row, just to build a `RichText`. Build the `RichText` from the borrowed `&str` instead; only `publish_text` and `bytes` need to allocate.
9. `src/ui/topic_view.rs:353-359` — `let mut count = tab.count; … tab.count = count;` is a needless copy. Pass `&mut tab.count` to `DragValue` directly.
10. `src/ui/topic_view.rs:480-482`, `src/ui/tabs.rs:166-170` — the `%Y-%m-%d %H:%M:%S` literal appears twice more although `MOMENT` is defined. `publish_text` and `an_hour_ago` should use one shared const.
11. `src/ui/topic_view.rs:457` — `value_view::cached(ui, (0, index, 0), ..)` keys the cache by list index. Streaming inserts shift indices, and a new read reuses index 0. `Entry::holds` compares only length and 64-byte edges, so two same-length payloads that differ only in the middle can show the previous payload. Low odds, but the pane is wrong when it happens. Key by something stable, such as the message's position in the broker, or hash the id into the cell.
12. `src/ui/app/view.rs:1198-1203` — `match … { Some(topic) => topic_view::show(..), None => Vec::new() }` reads better as `.map_or_default(..)` or `let Some(..) else`. Taste.

## Notes

- Findings 5-12 are minor. Findings 1 and 2 are the ones I would not leave.





### test-coverage
# Y-35 review r1 — test-coverage

`cargo test -q` passes. Findings:

1. src/pulsar/messages.rs:61 (`Position::at_or_after`) and test at messages.rs:~470 — the helper is called nowhere outside its own test (`walk_from` uses `at.ledger >= end.ledger` instead). The test pins dead code and catches no bug in the walk; the real end-of-topic logic has no direct test. Delete both, or use the helper in `walk_from`.
2. src/pulsar/worker.rs:544 (`walk_front`) — the "same id twice means the end" break has no test. Every Earliest test has a broker with enough distinct messages. Removing the break makes Earliest(N) on a short topic list the last message N times. Add a worker test: Earliest(5), the broker answers 247:0, 247:1, 247:1 → 2 messages, QueryDone 2. The live short-topic test only covers Latest.
3. src/pulsar/worker.rs:575 (`walk_from`) — termination at the topic end has no test. The 3-message test ends because the fake broker has no 4th answer, and the next-ledger test ends on `count`. The `at.ledger >= end.ledger` break and the `next.ledger > at.ledger` guard, the only guards against an endless forward walk, are untested. Add a case: a refused entry in the last ledger ends the walk with QueryDone, not a loop or a failure. Add a case: `messageid` naming the same or an earlier ledger ends the walk.
4. AC "binary shows as hex" — no test sends a non-UTF-8 payload through `show_payload` / the Messages page (`topic_view.rs` tests, live page test). `value_view` tests prove the hex shape, but not that the pane feeds the raw `Vec<u8>`. A switch to `String::from_utf8_lossy` in the pane would pass every test. Add a topic_view test: payload `[0xff,0x00,…]` → the pane draws the "hex" label.
5. AC "payload over 1 MiB is cut with a note" — `message()` cut (messages.rs) and the note (topic_view.rs `a_payload_cut_short…`) are tested separately. No test shows that a body over `BODY_LIMIT`/1 MiB, as read by the worker, reaches the page as a cut payload with the true size. Check what `request()` does with a body above BODY_LIMIT. If it truncates before `message()`, `size` is the truncated length and the note never shows for a real message. Cover this with a worker test using a >1 MiB body.
6. src/pulsar/messages.rs `file()` — tests cover distinct publish times only. Messages published in one millisecond (batched produce, as the live test does) hit the `>=` / `<=` tie branches; no test pins their order. Also no test files messages from two parts of a partitioned topic into one window with `count` truncation (merge order across parts). Add a tie case and a two-part interleave case.
7. src/ui/app/tests/pulsar.rs — Stop is not tested at app level. `topic_view` tests the Stop action and the worker tests the cancel flag. Nothing shows `TopicAction::Stop` reaching `uplink.cancel`, or that a stopped read leaves the tab usable (running state cleared, messages kept). Add one app test: Read, send a message, Stop, `QueryFailed(cancelled)` → the message stays and the tab is idle.
8. tests/live_pulsar.rs `a_walk_from_a_time…` — AC "From resolves via messageid/{ts}" is live-covered only against a single ledger. The ledger hop is mock-only. Acceptable, but the mock (worker.rs:1785) invents the broker's `messageid` answer for `published+1`; nothing live checks that shape. Low priority.
9. src/ui/app/tests/pulsar.rs:~655 — the grep assertion mixes two behaviours (streaming, grep) in one test. The final `Earliest(3)` "starts over" assertion checks `messages.is_empty()` but not that `selected` and the previous grep/ask are reset. A stale `selected` index after a refill is the plausible bug (index out of range or the wrong row). Assert `selected` after the restart.




