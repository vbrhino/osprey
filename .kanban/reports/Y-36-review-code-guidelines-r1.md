# Y-36 review — code-guidelines, round 1

Ran: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` — all clean. No `#[allow]`, no non-test `unwrap()`.

## Findings (minor, none a defect)

- src/ui/tabs.rs `Tabs::open_topic` — builds `format!("GET {line}")` by hand; `TopicTab::request_line()` already does the same → two places must agree on the console line (`Tab::sync` compares them via `request_line`). Build the `TopicTab` first, then use `request_line()`.
- src/ui/topic_view.rs:11 — `NOT_SHOWN` redefined; `src/ui/key_header.rs:14` already has the same `"n/a"` const → import it instead of a second copy.
- src/ui/topic_view.rs — `partitions_text`, `rate_text`, `storage_text`, `warns` are `pub` but used only inside the module (and its tests) → drop `pub`. `storage_text` is a one-line wrapper over `bytes`; call `bytes` directly.
- src/pulsar/tree.rs `topic_stats` — `Some(_) => body["partitions"].as_u64()` re-indexes the value the `match` already holds → `Some(other) => other.as_u64().unwrap_or_default()`.
- src/ui/topic_view.rs `show_header` — `ui.add(egui::Spinner::new())` while `show` uses `ui.spinner()` → one form.
- src/pulsar/worker.rs `now_ms` — `as_millis() as i64` casts u128 silently; `i64::try_from(..).unwrap_or(i64::MAX)` or keep as is (epoch ms fits for ~292M years). Taste only.

VERDICT: accept

KANBAN-DONE Y-36
